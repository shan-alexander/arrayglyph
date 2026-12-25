//! The [`ag!`](crate::ag) symbols: a printer, and a parser that shares the
//! Rust side's lexer, calls and paths.
//!
//! Binding strength, loosest first (see [`Prec`]):
//!
//! | level | forms | associativity |
//! |---|---|---|
//! | `Sum` | `a + b`, `a - b` | left |
//! | `Product` | `a * b`, `a / b`, `a @ b` | left |
//! | `Prefix` | `+#x`, `+#.x`, `+#:x`, `+#:.x`, `~x`, `&x` | nests to the right |
//! | `Postfix` | `x`, `3`, `x.f(…)`, `f::<n>()`, `( … )` | — |

use super::rust::{self, Parser, Tok};
use super::{Expr, ExprKind, Func, LineIndex, ParseError, Span, Style};
use std::collections::HashMap;

/// How tightly a form binds, loosest first. This is Rust's own order; unlike
/// glyph text there is no level for max and min, which are method calls here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Prec {
    Sum,
    Product,
    Prefix,
    Postfix,
}

impl Prec {
    fn tighter(self) -> Prec {
        match self {
            Prec::Sum => Prec::Product,
            Prec::Product => Prec::Prefix,
            Prec::Prefix | Prec::Postfix => Prec::Postfix,
        }
    }
}

fn prec(e: &Expr) -> Prec {
    match &e.kind {
        ExprKind::Dyadic(Func::Add | Func::Sub, ..) => Prec::Sum,
        ExprKind::Dyadic(Func::Mul | Func::Div, ..) | ExprKind::MatMul(..) => Prec::Product,
        ExprKind::Reduce(..) | ExprKind::Scan(..) | ExprKind::Transpose(_) => Prec::Prefix,
        _ => Prec::Postfix,
    }
}

/// The character that `#` follows in a reduction or scan.
const fn symbol(f: Func) -> char {
    match f {
        Func::Add => '+',
        Func::Sub => '-',
        Func::Mul => '*',
        Func::Div => '/',
        Func::Max => '>',
        Func::Min => '<',
    }
}

fn from_symbol(p: &str) -> Option<Func> {
    match p {
        ">" => Some(Func::Max),
        "<" => Some(Func::Min),
        _ => Func::from_macro_token(p),
    }
}

/// How often each variable occurs, to know which operands must be borrowed.
type Uses<'a> = HashMap<&'a str, usize>;

fn count<'a>(e: &'a Expr, uses: &mut Uses<'a>) {
    match &e.kind {
        ExprKind::Ident(s) => *uses.entry(s).or_default() += 1,
        ExprKind::Scalar(_) | ExprKind::Strand(_) | ExprKind::Iota(_) => {}
        ExprKind::Shape(x)
        | ExprKind::Transpose(x)
        | ExprKind::Reshape(_, x)
        | ExprKind::Reduce(_, _, x)
        | ExprKind::Scan(_, _, x)
        | ExprKind::Apply(_, x) => count(x, uses),
        ExprKind::Dyadic(_, a, b) | ExprKind::MatMul(a, b) => {
            count(a, uses);
            count(b, uses);
        }
    }
}

pub(super) fn print(e: &Expr) -> String {
    let mut uses = Uses::new();
    count(e, &mut uses);
    show(e, &uses)
}

/// Prints `e`, parenthesised if it binds looser than `min`.
fn at(e: &Expr, min: Prec, uses: &Uses<'_>) -> String {
    let s = show(e, uses);
    if prec(e) < min { format!("({s})") } else { s }
}

/// An operand of `+ - * /`, which take their arrays by value: a variable that
/// occurs again elsewhere is borrowed.
fn operand(e: &Expr, min: Prec, uses: &Uses<'_>) -> String {
    match &e.kind {
        ExprKind::Ident(s) if uses.get(s.as_str()).is_some_and(|&n| n > 1) => format!("&{s}"),
        _ => at(e, min, uses),
    }
}

fn show(e: &Expr, uses: &Uses<'_>) -> String {
    let p = prec(e);
    let prefix = |x: &Expr| at(x, Prec::Prefix, uses);
    let postfix = |x: &Expr| at(x, Prec::Postfix, uses);
    let axis = |k: usize| if k == 0 { "" } else { "." };
    match &e.kind {
        ExprKind::Ident(_) | ExprKind::Scalar(_) | ExprKind::Strand(_) | ExprKind::Iota(_) => {
            rust::print(e, Style::Method)
        }
        ExprKind::Shape(x) => format!("{}.shape()", postfix(x)),
        ExprKind::Reshape(dims, x) => {
            format!("{}.reshape::<{}>()", postfix(x), rust::dims(dims))
        }
        ExprKind::Transpose(x) => format!("~{}", prefix(x)),
        ExprKind::Reduce(f, k, x) => format!("{}#{}{}", symbol(*f), axis(*k), prefix(x)),
        ExprKind::Scan(f, k, x) => format!("{}#:{}{}", symbol(*f), axis(*k), prefix(x)),
        ExprKind::Dyadic(f @ (Func::Max | Func::Min), a, b) => {
            format!("{}.zip_with(&{}, {})", postfix(a), prefix(b), f.rust_name())
        }
        ExprKind::Dyadic(f, a, b) => {
            let right = match (&b.kind, &a.kind) {
                // Array against scalar. Two scalars both stay arrays, so that
                // Rust can tell the type of the pair.
                (ExprKind::Scalar(n), left) if !matches!(left, ExprKind::Scalar(_)) => n.clone(),
                _ => operand(b, p.tighter(), uses),
            };
            format!("{} {} {right}", operand(a, p, uses), symbol(*f))
        }
        ExprKind::MatMul(a, b) => {
            format!("{} @ {}", at(a, p, uses), at(b, p.tighter(), uses))
        }
        ExprKind::Apply(t, x) => format!("{}.call(&{})", rust::print_train(t), prefix(x)),
    }
}

/// The parts of the grammar that differ from the canonical Rust subset. Calls
/// and paths come from [`Parser::postfix`], which reads its arguments as
/// notation when `symbols` is set.
impl Parser {
    pub(super) fn sum(&mut self) -> Result<Expr, ParseError> {
        self.infix(Prec::Sum)
    }

    /// `level := tighter (op_at_level tighter)*`, folded to the left.
    fn infix(&mut self, level: Prec) -> Result<Expr, ParseError> {
        if level >= Prec::Prefix {
            return self.prefix();
        }
        let start = self.cur();
        let mut left = self.infix(level.tighter())?;
        loop {
            let op = match self.peek() {
                Some(Tok::Punct(p)) => *p,
                _ => return Ok(left),
            };
            let at_level = match op {
                "+" | "-" => Prec::Sum,
                "*" | "/" | "@" => Prec::Product,
                "%" => return self.err("`%` has no glyph form"),
                "<" | ">" => {
                    return self.err(format!(
                        "expected an operator before `{op}` (a reduction on the right needs \
                         its own, as in `a - {op}#b`)"
                    ));
                }
                _ => return Ok(left),
            };
            if at_level != level {
                return Ok(left);
            }
            if self.peek_at(1) == Some(&Tok::Punct("#")) {
                return self.err(format!(
                    "a symbol after an operand needs its own operator: `a + {op}#b`"
                ));
            }
            self.pos += 1;
            let right = self.infix(level.tighter())?;
            let (l, r) = (Box::new(left), Box::new(right));
            let kind = match from_symbol(op) {
                Some(f) => ExprKind::Dyadic(f, l, r),
                None => ExprKind::MatMul(l, r),
            };
            left = self.node(kind, start);
        }
    }

    /// prefix := (`+#` … | `~` | `&`) prefix | `-` NUM | postfix
    pub(super) fn prefix(&mut self) -> Result<Expr, ParseError> {
        let start = self.cur();
        let op = match self.peek() {
            Some(Tok::Punct(p)) => *p,
            _ => return self.postfix(),
        };
        if self.peek_at(1) == Some(&Tok::Punct("#")) {
            let Some(f) = from_symbol(op) else {
                return Err(ParseError::new(
                    Span::new(start.start, self.toks[self.pos + 1].0.end),
                    format!("`{op}#` is not a symbol (expected one of +# *# -# /# ># <#)"),
                ));
            };
            self.pos += 2;
            let scan = self.accept(":");
            let axis = usize::from(self.accept("."));
            let x = Box::new(self.prefix()?);
            let kind = if scan {
                ExprKind::Scan(f, axis, x)
            } else {
                ExprKind::Reduce(f, axis, x)
            };
            return Ok(self.node(kind, start));
        }
        match op {
            "~" => {
                self.pos += 1;
                let x = Box::new(self.prefix()?);
                Ok(self.node(ExprKind::Transpose(x), start))
            }
            // Borrowing says nothing about the value, so the tree drops it
            // and the printer writes it back where it is needed.
            "&" => {
                self.pos += 1;
                let mut x = self.prefix()?;
                x.span = Span::new(start.start, x.span.end);
                Ok(x)
            }
            "-" if matches!(self.peek_at(1), Some(Tok::Num(_))) => {
                let n = self.number()?;
                Ok(self.node(ExprKind::Scalar(n), start))
            }
            "-" => self.err("unary `-` has no glyph form, except on a number"),
            "#" => self.err("`#` must follow one of + * - / > <"),
            "@" => self.err("`@` needs a left operand"),
            _ => self.postfix(),
        }
    }

    fn accept(&mut self, p: &str) -> bool {
        let yes = self.is_punct(p);
        self.pos += usize::from(yes);
        yes
    }
}

/// Punctuation that only the notation uses.
const EXTRA: &[&str] = &["#", "@", "~", "%", ":"];

pub(super) fn parse(src: &str) -> Result<Expr, ParseError> {
    let idx = LineIndex::new(src);
    let mut p = Parser {
        toks: rust::lex(src, &idx, EXTRA)?,
        pos: 0,
        eof: idx.span(src.len(), src.len()),
        symbols: true,
    };
    let e = p.sum()?;
    if p.pos < p.toks.len() {
        return p.err("unexpected trailing input");
    }
    Ok(e)
}

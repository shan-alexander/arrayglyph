//! `arrayglyph-fmt`: converts between glyph notation, canonical verbose
//! Rust, and the `ag!` symbols.
//!
//! ```text
//! arrayglyph-fmt [--to-rust | --to-glyph | --to-symbols] [--from <glyph|rust|symbols>]
//!                [--style <method|macro|both>] [EXPR ...]
//! ```
//!
//! * `--to-rust` (default) desugars glyph notation. `--style` picks the Rust
//!   spelling of reductions and scans:
//!   * `method` (default): `+/(a × b)` → `a.zip_with(&b, Mul).sum::<1>()`
//!   * `macro`: `+/(a × b)` → `reduce!(+[1], a.zip_with(&b, Mul))`
//!   * `both`: prints the glyph, method and macro forms as labelled lines.
//! * `--to-glyph` compresses canonical Rust (either style, or the older
//!   spellings) back to glyphs. With `--style both` it also prints the two
//!   Rust forms; `method` and `macro` don't change glyph output.
//! * `--to-symbols` writes the `ag!` symbols: `+/(a × b)` → `+#.(a * b)`.
//!   `--style` doesn't change it.
//! * `--from` says what the input is. The default is `rust` with
//!   `--to-glyph` and `glyph` otherwise. `--from symbols` reads what goes
//!   inside `ag!( )`.
//!
//! With no `EXPR` arguments it converts stdin line by line, skipping blank
//! lines. Put `--` before expressions that start with `-` (`-- -⍀m`), as
//! with any clap CLI. It exits with status 1 if any input fails to parse, and 2 on a
//! usage error.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use arrayglyph::printer::{Expr, ParseError, Style};
use clap::{Parser, ValueEnum};

/// Convert between arrayglyph glyph notation, canonical verbose Rust, and ag! symbols.
#[derive(Debug, Parser)]
#[command(
    name = "arrayglyph-fmt",
    version,
    after_help = "With no EXPR, reads one expression per line from stdin.\n\n\
examples:\n  \
arrayglyph-fmt '+/(a × b)'\n  \
arrayglyph-fmt --style macro '+/(a × b)'\n  \
arrayglyph-fmt --style both '(+/ ∘ ⍉) m'\n  \
arrayglyph-fmt -- '-⍀m'\n  \
arrayglyph-fmt --to-glyph 'a.zip_with(&b, Mul).sum::<1>()'\n  \
arrayglyph-fmt --to-symbols '+/(a × b)'\n  \
arrayglyph-fmt --from symbols --to-glyph '+#.(a * b)'"
)]
struct Cli {
    /// Glyph notation -> canonical verbose Rust (the default).
    #[arg(long, conflicts_with_all = ["to_glyph", "to_symbols"])]
    to_rust: bool,

    /// Canonical verbose Rust -> glyph notation.
    #[arg(long, conflicts_with = "to_symbols")]
    to_glyph: bool,

    /// Glyph notation -> ag! symbols, without the `ag!( )`.
    #[arg(long)]
    to_symbols: bool,

    /// What the input is. Default: rust with --to-glyph, glyph otherwise.
    #[arg(long, value_enum)]
    from: Option<Notation>,

    /// Rust spelling for reductions and scans.
    #[arg(long, value_enum, default_value_t = StyleArg::Method)]
    style: StyleArg,

    /// Expressions to convert. Reads stdin, one per line, if none are given.
    /// Put `--` before an expression that starts with `-`, e.g. `-- -⍀m`.
    exprs: Vec<String>,
}

impl Cli {
    fn input(&self) -> Notation {
        self.from.unwrap_or(if self.to_glyph {
            Notation::Rust
        } else {
            Notation::Glyph
        })
    }

    fn output(&self) -> Notation {
        if self.to_glyph {
            Notation::Glyph
        } else if self.to_symbols {
            Notation::Symbols
        } else {
            Notation::Rust
        }
    }
}

/// A way to write an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Notation {
    /// APL-style glyphs: `+/(a × b)`.
    Glyph,
    /// Canonical verbose Rust, in either style.
    Rust,
    /// What goes inside `ag!( )`: `+#.(a * b)`.
    Symbols,
}

impl Notation {
    fn parse(self, src: &str) -> Result<Expr, ParseError> {
        match self {
            Notation::Glyph => Expr::parse_glyph(src),
            Notation::Rust => Expr::parse_rust(src),
            Notation::Symbols => Expr::parse_symbols(src),
        }
    }
}

/// The `--style` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum StyleArg {
    /// Named methods with a const axis: `m.sum::<0>()`, `m.cumprod::<1>()`.
    Method,
    /// Macros with a bracketed axis: `reduce!(+[0], m)`, `scan!(*[1], m)`.
    Macro,
    /// Glyph, method and macro forms on three labelled lines.
    Both,
}

fn render(expr: &Expr, to: Notation, style: StyleArg) -> String {
    match (style, to) {
        (_, Notation::Symbols) => expr.to_symbols(),
        (StyleArg::Both, _) => format!(
            "glyph:  {}\nmethod: {}\nmacro:  {}",
            expr.to_glyph(),
            expr.to_rust_styled(Style::Method),
            expr.to_rust_styled(Style::Macro)
        ),
        (_, Notation::Glyph) => expr.to_glyph(),
        (StyleArg::Method, Notation::Rust) => expr.to_rust_styled(Style::Method),
        (StyleArg::Macro, Notation::Rust) => expr.to_rust_styled(Style::Macro),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let (from, to) = (cli.input(), cli.output());

    let inputs: Vec<String> = if cli.exprs.is_empty() {
        io::stdin().lock().lines().map_while(Result::ok).collect()
    } else {
        cli.exprs.clone()
    };

    let mut ok = true;
    let mut out = io::stdout().lock();
    for line in inputs.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        match from.parse(line) {
            Ok(expr) => {
                let _ = writeln!(out, "{}", render(&expr, to, cli.style));
            }
            Err(e) => {
                ok = false;
                // Minimal caret; rich span rendering is Phase 2.
                eprintln!(
                    "error: {e}\n  {line}\n  {}^",
                    " ".repeat(e.span.start.col - 1)
                );
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn style_flag_spellings() {
        let cli = Cli::try_parse_from(["fmt", "--style", "macro", "+/m"]).unwrap();
        assert_eq!(cli.style, StyleArg::Macro);
        let cli = Cli::try_parse_from(["fmt", "+/m"]).unwrap();
        assert_eq!(cli.style, StyleArg::Method);
        assert!(Cli::try_parse_from(["fmt", "--style", "keyword"]).is_err());
        assert!(Cli::try_parse_from(["fmt", "--to-rust", "--to-glyph"]).is_err());
        // Flags may follow expressions; `--` passes expressions that start with `-`.
        let cli = Cli::try_parse_from(["fmt", "+/m", "--style", "macro"]).unwrap();
        assert_eq!(
            (cli.style, cli.exprs.as_slice()),
            (StyleArg::Macro, &["+/m".to_string()][..])
        );
        let cli = Cli::try_parse_from(["fmt", "--style", "both", "--", "-⍀m", "-/v"]).unwrap();
        assert_eq!(cli.exprs, ["-⍀m", "-/v"]);
    }

    #[test]
    fn render_each_style() {
        let e = Expr::parse_glyph("+/(a × b)").unwrap();
        assert_eq!(
            render(&e, Notation::Rust, StyleArg::Method),
            "a.zip_with(&b, Mul).sum::<1>()"
        );
        assert_eq!(
            render(&e, Notation::Rust, StyleArg::Macro),
            "reduce!(+[1], a.zip_with(&b, Mul))"
        );
        assert_eq!(
            render(&e, Notation::Rust, StyleArg::Both),
            "glyph:  +/(a × b)\nmethod: a.zip_with(&b, Mul).sum::<1>()\nmacro:  reduce!(+[1], a.zip_with(&b, Mul))"
        );
        let r = Expr::parse_rust("reduce!(+[1], m)").unwrap();
        assert_eq!(render(&r, Notation::Glyph, StyleArg::Macro), "+/m");
        assert_eq!(render(&r, Notation::Symbols, StyleArg::Both), "+#.m");
    }

    #[test]
    fn notation_flags() {
        let ends = |args: &[&str]| {
            let cli = Cli::try_parse_from([&["fmt"], args].concat()).unwrap();
            (cli.input(), cli.output())
        };
        use Notation::{Glyph, Rust, Symbols};
        assert_eq!(ends(&[]), (Glyph, Rust));
        assert_eq!(ends(&["--to-glyph"]), (Rust, Glyph));
        assert_eq!(ends(&["--to-symbols"]), (Glyph, Symbols));
        assert_eq!(ends(&["--from", "symbols"]), (Symbols, Rust));
        assert_eq!(ends(&["--from", "symbols", "--to-glyph"]), (Symbols, Glyph));
        assert_eq!(ends(&["--from", "rust", "--to-symbols"]), (Rust, Symbols));
        assert!(Cli::try_parse_from(["fmt", "--to-symbols", "--to-glyph"]).is_err());
        assert!(Cli::try_parse_from(["fmt", "--to-symbols", "--to-rust"]).is_err());
    }
}

//! How often each variable occurs in an expression.
//!
//! The Rust side and the `ag!` side both need it: an operation that takes its
//! array by value moves a variable, so one that occurs again must be borrowed
//! or cloned there for the printed text to compile.

use super::{Expr, ExprKind};
use std::collections::HashMap;

pub(super) struct Uses<'a>(HashMap<&'a str, usize>);

impl<'a> Uses<'a> {
    /// Counts the variables of the whole expression that is being printed.
    pub(super) fn of(e: &'a Expr) -> Self {
        let mut uses = Uses(HashMap::new());
        uses.count(e);
        uses
    }

    /// Is `e` a variable that occurs more than once?
    pub(super) fn repeats(&self, e: &Expr) -> bool {
        matches!(&e.kind, ExprKind::Ident(s) if self.0.get(s.as_str()).is_some_and(|&n| n > 1))
    }

    fn count(&mut self, e: &'a Expr) {
        match &e.kind {
            ExprKind::Ident(s) => *self.0.entry(s).or_default() += 1,
            ExprKind::Scalar(_) | ExprKind::Strand(_) | ExprKind::Iota(_) => {}
            ExprKind::Shape(x)
            | ExprKind::Transpose(x)
            | ExprKind::Reshape(_, x)
            | ExprKind::Reduce(_, _, x)
            | ExprKind::Scan(_, _, x)
            | ExprKind::Apply(_, x) => self.count(x),
            ExprKind::Dyadic(_, a, b) | ExprKind::MatMul(a, b) => {
                self.count(a);
                self.count(b);
            }
        }
    }
}

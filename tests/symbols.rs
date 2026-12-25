//! `ag!` against the hand-written method forms.

use arrayglyph::op::{Add, Div, Dyadic, Mul, Sub};
use arrayglyph::{Array, Vector, ag, iota};

/// A matrix of small values, none of them zero, so it can also divide.
fn m<const R: usize, const C: usize>(seed: usize) -> Array<f64, R, C> {
    Array::from_fn(|r, c| ((r * 31 + c * 17 + seed * 7) % 13) as f64 - 5.5)
}

/// Each `ag!` form next to the method form it stands for.
macro_rules! same {
    ($($ag:expr => $method:expr;)*) => {
        $(assert_eq!($ag, $method, "{}", stringify!($ag));)*
    };
}

/// Every prefix symbol that reduces or scans **down the columns** (axis 0).
fn down_columns<const R: usize, const C: usize>() {
    let x = m::<R, C>(1);
    same! {
        ag!(+#x) => x.sum::<0>();
        ag!(*#x) => x.prod::<0>();
        ag!(>#x) => x.max::<0>();
        ag!(<#x) => x.min::<0>();
        ag!(-#x) => x.reduce_axis::<0>(Sub);
        ag!(/#x) => x.reduce_axis::<0>(Div);
        ag!(+#:x) => x.cumsum::<0>();
        ag!(*#:x) => x.cumprod::<0>();
        ag!(>#:x) => x.cummax::<0>();
        ag!(<#:x) => x.cummin::<0>();
        ag!(-#:x) => x.scan_axis::<0>(Sub);
        ag!(/#:x) => x.scan_axis::<0>(Div);
    }
}

/// Every prefix symbol that reduces or scans **along the rows** (axis 1).
fn along_rows<const R: usize, const C: usize>() {
    let x = m::<R, C>(2);
    same! {
        ag!(+#.x) => x.sum::<1>();
        ag!(*#.x) => x.prod::<1>();
        ag!(>#.x) => x.max::<1>();
        ag!(<#.x) => x.min::<1>();
        ag!(-#.x) => x.reduce_axis::<1>(Sub);
        ag!(/#.x) => x.reduce_axis::<1>(Div);
        ag!(+#:.x) => x.cumsum::<1>();
        ag!(*#:.x) => x.cumprod::<1>();
        ag!(>#:.x) => x.cummax::<1>();
        ag!(<#:.x) => x.cummin::<1>();
        ag!(-#:.x) => x.scan_axis::<1>(Sub);
        ag!(/#:.x) => x.scan_axis::<1>(Div);
    }
}

#[test]
fn every_reduction_and_scan_on_several_shapes() {
    down_columns::<2, 2>();
    down_columns::<3, 4>();
    down_columns::<5, 3>();
    down_columns::<4, 1>(); // a column: only axis 0 has anything to fold
    along_rows::<2, 2>();
    along_rows::<3, 4>();
    along_rows::<5, 3>();
    along_rows::<1, 6>(); // a row: only axis 1 has anything to fold
}

#[test]
fn folds_go_left_to_right() {
    let v = Array::vector([64.0, 4.0, 2.0]);
    assert_eq!(ag!(-#.v).item(), 58.0); // (64 - 4) - 2
    assert_eq!(ag!(/#.v).item(), 8.0); // (64 / 4) / 2
    assert_eq!(ag!(-#:.v).as_slice(), &[64.0, 60.0, 58.0]);
    assert_eq!(ag!(/#:.v).as_slice(), &[64.0, 16.0, 8.0]);
    assert_eq!(ag!(-#.v), arrayglyph::reduce!(-[1], v));
    assert_eq!(ag!(/#:.v), arrayglyph::scan!(/[1], v));
}

/// `%` has no marker in the crate, so the method form brings its own.
struct Remainder;

impl Dyadic<f64> for Remainder {
    const GLYPH: char = '|';
    const NAME: &'static str = "Remainder";
    const ASSOCIATIVE: bool = false;
    fn apply(a: f64, b: f64) -> f64 {
        a % b
    }
}

/// The precedence table: prefixes, then `* / % @`, then `+ -`.
fn precedence<const R: usize, const C: usize>() {
    let (a, b, c) = (m::<R, C>(1), m::<R, C>(2), m::<R, C>(3));
    let t = m::<C, R>(4);
    let s = m::<C, C>(5);
    same! {
        ag!(&a + &b * &c) => a.zip_with(&b.zip_with(&c, Mul), Add);
        ag!(&a * &b + &c) => a.zip_with(&b, Mul).zip_with(&c, Add);
        ag!(&a - &b - &c) => a.zip_with(&b, Sub).zip_with(&c, Sub);
        ag!(&a / &b / &c) => a.zip_with(&b, Div).zip_with(&c, Div);
        ag!(&a % &b * &c) => a.zip_with(&b, Remainder).zip_with(&c, Mul);
        ag!(&a - &b / &c + &a) => a.zip_with(&b.zip_with(&c, Div), Sub).zip_with(&a, Add);
        ag!((&a + &b) * &c) => a.zip_with(&b, Add).zip_with(&c, Mul);
        ag!(&a * 2.0 + 1.0) => a.clone().map(|x| x * 2.0 + 1.0);
        ag!(-&a) => a.clone().map(|x| -x);
        ag!(- -&a) => a.clone();
        ag!(-&a + &b) => b.zip_with(&a, Sub);
        ag!(-(&a + &b)) => a.zip_with(&b, Add).map(|x| -x);
        // `@` binds like `*`, left to right.
        ag!(a @ t) => a.matmul(&t);
        ag!(a @ t @ b) => a.matmul(&t).matmul(&b);
        ag!(&a * &b @ t) => a.zip_with(&b, Mul).matmul(&t);
        ag!(&a / &b @ t) => a.zip_with(&b, Div).matmul(&t);
        ag!(a @ s * &b) => a.matmul(&s).zip_with(&b, Mul);
        ag!(a @ s / &b) => a.matmul(&s).zip_with(&b, Div);
        ag!(&a + &b @ s) => a.zip_with(&b.matmul(&s), Add);
        ag!(a @ s - &b) => a.matmul(&s).zip_with(&b, Sub);
        ag!(a @ (&s + &s)) => a.matmul(&s.map(|x| x + x));
        ag!(~a) => a.transpose();
        ag!(~~a) => a.clone();
        ag!(~a @ b) => a.transpose().matmul(&b);
        ag!(a @ ~b) => a.matmul(&b.transpose());
        ag!(-~a) => -a.transpose();
        ag!(~(&a + &b)) => a.zip_with(&b, Add).transpose();
    }
}

/// Reductions inside longer expressions.
fn reductions_in_expressions<const R: usize, const C: usize>() {
    let (a, b) = (m::<R, C>(1), m::<R, C>(2));
    same! {
        ag!(>#a - <#a) => a.max::<0>() - a.min::<0>();
        ag!(>#.a - <#.a) => a.max::<1>() - a.min::<1>();
        ag!(+#a / 4.0) => a.sum::<0>() / 4.0;
        ag!(+#a * +#b) => a.sum::<0>() * b.sum::<0>();
        ag!(+#a + +#b) => a.sum::<0>() + b.sum::<0>();
        ag!(+#a - -#b) => a.sum::<0>() - b.reduce_axis::<0>(Sub);
        ag!(+#a + -+#b) => a.sum::<0>() + -b.sum::<0>();
        ag!(+#(&a * &b)) => a.zip_with(&b, Mul).sum::<0>();
        ag!(>#+#:a) => a.cumsum::<0>().max::<0>();
        ag!(+#.<#:.a) => a.cummin::<1>().sum::<1>();
        ag!(>#~a) => a.transpose().max::<0>();
        ag!(~+#a) => a.sum::<0>().transpose();
        ag!(~a @ +#.b) => a.transpose().matmul(&b.sum::<1>());
        ag!(-#+#:a) => a.cumsum::<0>().reduce_axis::<0>(Sub);
    }
}

#[test]
fn precedence_matches_the_method_forms() {
    precedence::<2, 2>();
    precedence::<3, 4>();
    precedence::<4, 2>();
    reductions_in_expressions::<2, 2>();
    reductions_in_expressions::<3, 4>();
    reductions_in_expressions::<4, 3>();
}

#[test]
fn minus_runs_into_the_next_symbol() {
    // Rust reads `->` as one token, so these need their own rules.
    let x = m::<3, 3>(1);
    same! {
        ag!(->#x) => -x.max::<0>();
        ag!(<#x ->#x) => x.min::<0>() - x.max::<0>();
        ag!(<#x - >#x) => x.min::<0>() - x.max::<0>();
    }
}

#[derive(Clone)]
struct Data {
    values: Array<f64, 2, 3>,
    scale: (f64, f64),
}

impl Data {
    fn values(&self) -> &Array<f64, 2, 3> {
        &self.values
    }
    fn shifted(&self, by: f64, times: f64) -> Array<f64, 2, 3> {
        &self.values * times + by
    }
}

#[test]
fn postfix_binds_before_a_prefix() {
    let d = Data {
        values: m(1),
        scale: (2.0, 3.0),
    };
    same! {
        // the call happens first, then the sum
        ag!(+#d.shifted(1.0, 2.0)) => d.shifted(1.0, 2.0).sum::<0>();
        ag!(+#d.values) => d.values.sum::<0>();
        ag!(~d.values()) => d.values().transpose();
        ag!(-d.scale.0) => -2.0;
    }
    // parentheses make the reduction happen first
    let v = Array::vector([1.0, 2.0, 3.0]);
    assert_eq!(ag!((+#.v).item()), 6.0);
    assert_eq!(ag!((+#.v).item() * 2.0), 12.0);
}

#[test]
fn ordinary_rust_operands() {
    mod consts {
        pub const TWO: f64 = 2.0;
    }
    fn twice(a: Array<f64, 2, 3>, k: f64) -> Array<f64, 2, 3> {
        a * k
    }
    fn halve(x: f64) -> Option<f64> {
        Some(ag!(halve_inner(x)? / 2.0))
    }
    fn halve_inner(x: f64) -> Option<f64> {
        Some(x)
    }

    let d = Data {
        values: m(3),
        scale: (2.0, 3.0),
    };
    let a = d.values.clone();
    let list = [d.clone(), d.clone()];
    let i = 1;
    let r = &a;
    same! {
        ag!(consts::TWO * 3.0) => 6.0;
        ag!(::core::f64::consts::PI) => ::core::f64::consts::PI;
        // commas in calls, with a symbol in an argument
        ag!(twice(&a + &a, consts::TWO)) => a.clone().map(|x| x * 4.0);
        ag!(d.shifted(d.scale.0, d.scale.1,)) => d.shifted(2.0, 3.0);
        // array literals, repeat literals and tuples
        ag!(Array::vector([1.0 + 1.0, -2.0, 3.0 * 2.0])) => Array::vector([2.0, -2.0, 6.0]);
        ag!(+#.Array::vector([1.0, 2.0])) => Array::vector([3.0]);
        ag!([1; 3]) => [1, 1, 1];
        ag!([1, 2,]) => [1, 2];
        ag!((1, 2 + 3)) => (1, 5);
        ag!((1,)) => (1,);
        ag!(()) => ();
        ag!(vec![1, 2].len()) => 2;
        // turbofish, including nested generics
        ag!(iota::<4>()) => iota::<4>();
        ag!(+#.iota::<4>()) => Vector::vector([6]);
        ag!(Vec::<Vec<Vec<u8>>>::new().len()) => 0;
        ag!(Vec::<Option<u8>>::new().len()) => 0;
        ag!(d.values.map({ |x| x }).sum::<0>()) => a.sum::<0>();
        // indexing and method chains
        ag!(list[i].values[(0, 1)] * 2.0) => a[(0, 1)] * 2.0;
        ag!(+#list[i - 1].values) => a.sum::<0>();
        ag!((&a + &a).sum::<0>()) => a.clone().map(|x| x * 2.0).sum::<0>();
        // unary operators
        ag!(*r.row(0).first().unwrap()) => a[(0, 0)];
        ag!(!true) => false;
        ag!(&mut 1) => &mut 1;
        ag!(a[(0, 0)] - -1.0) => a[(0, 0)] + 1.0;
        // braces pass anything else through
        ag!(+#{ a.clone().map(|x| if x > 0.0 { x } else { 0.0 }) })
            => a.clone().map(|x| x.max(0.0)).sum::<0>();
        ag!(a.clone().map({ |x| x * x }).sum::<1>()) => a.zip_with(&a, Mul).sum::<1>();
        ag!({ 1..8 }.len() * 2) => 14;
        ag!([+#&a, >#&a]) => [a.sum::<0>(), a.max::<0>()];
    }
    assert_eq!(halve(8.0), Some(4.0));
}

#[test]
fn reductions_borrow_and_elementwise_takes_ownership_only_without_amp() {
    let a = m::<2, 2>(1);
    let _ = ag!(+#a + >#a); // neither moves `a`
    let _ = ag!(~a @ a);
    let _ = ag!(&a + &a);
    let b = ag!(a + 1.0); // moves `a`, as `a + 1.0` would
    assert_eq!(b, m::<2, 2>(1).map(|x| x + 1.0));
}

#[test]
fn non_array_expressions_keep_rust_meaning() {
    let (a, b, c) = (17_i64, 5_i64, 3_i64);
    same! {
        ag!(a - b - c) => 9;
        ag!(a / b * c) => 9;
        ag!(a % b + c) => 5;
        ag!(a - b * -c) => 32;
        ag!((a - b) * c) => 36;
    }
}

#[test]
fn elementwise_operators_take_owned_and_borrowed_arrays() {
    let a = Array::vector([17_i32, 23]);
    let b = Array::vector([5_i32, 4]);
    for (got, want) in [
        (ag!(&a % &b), [2, 3]),
        (ag!(a.clone() % &b), [2, 3]),
        (ag!(&a % b.clone()), [2, 3]),
        (ag!(a.clone() % b.clone()), [2, 3]),
        (ag!(&a % 10), [7, 3]),
        (ag!(&a - &b - &b), [7, 15]),
        (ag!(&a / (&b - &a + &a)), [3, 5]),
    ] {
        assert_eq!(got, Array::vector(want));
    }
}

/// A little under the sizes the `ag!` docs give for the default recursion
/// limit. Attributes around a function use up a step or two of their own.
#[test]
fn long_expressions_fit_the_default_recursion_limit() {
    let (n, x) = (1_u64, Array::from_rows([[1_u64, 1], [1, 1]]));
    let plain = ag!(n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n
        + n);
    let prefixed = ag!(+#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x + +#x);
    let calls = ag!(x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>()
        + x.sum::<0>());
    let pairs = ag!((&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x)
        + (&x * &x));
    let products = ag!(x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x @ x);
    assert_eq!(plain, 60);
    assert_eq!(prefixed.as_slice(), &[60, 60]);
    assert_eq!(calls.as_slice(), &[26, 26]);
    assert_eq!(pairs, Array::splat(9));
    assert_eq!(products, Array::splat(1 << 24));
}

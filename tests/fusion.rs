//! The one-loop form of `ag!(+#( … ))` against the method calls, which build
//! every intermediate array.

use std::cell::RefCell;
use std::ops::{Add, Mul, Sub};

use arrayglyph::op::{Div, Sub as SubOp};
use arrayglyph::{Array, ag};

/// An element that writes down what was done to it, in order.
#[derive(Debug, Default, Clone, PartialEq, PartialOrd)]
struct Term(String);

thread_local! {
    static LOG: RefCell<Vec<char>> = const { RefCell::new(Vec::new()) };
}

fn term(op: char, a: Term, b: Term) -> Term {
    LOG.with_borrow_mut(|log| log.push(op));
    Term(format!("({} {op} {})", a.0, b.0))
}

impl Add for Term {
    type Output = Term;
    fn add(self, rhs: Term) -> Term {
        term('+', self, rhs)
    }
}

impl Sub for Term {
    type Output = Term;
    fn sub(self, rhs: Term) -> Term {
        term('-', self, rhs)
    }
}

impl Mul for Term {
    type Output = Term;
    fn mul(self, rhs: Term) -> Term {
        term('*', self, rhs)
    }
}

fn terms<const R: usize, const C: usize>(name: &str) -> Array<Term, R, C> {
    Array::from_fn(|r, c| Term(format!("{name}{r}.{c}")))
}

fn log_of<T>(f: impl FnOnce() -> T) -> String {
    LOG.with_borrow_mut(Vec::clear);
    f();
    LOG.with_borrow(|log| log.iter().collect())
}

/// The sign that the loop really is one loop: each element goes through the
/// whole expression before the next one starts.
#[test]
fn elements_are_taken_through_the_whole_expression_one_at_a_time() {
    let (x, y) = (terms::<1, 3>("x"), terms::<1, 3>("y"));
    assert_eq!(log_of(|| ag!(+#.((&x - &y) * &x))), "-*-*+-*+");
    // Method calls finish one operator over the whole array first.
    assert_eq!(log_of(|| (&(&x - &y) * &x).sum::<1>()), "---***++");
}

/// Every element of every result is built by the same operations in the same
/// order as in the method form, for every reduction and scan.
fn same_operations<const R: usize, const C: usize>() {
    let (x, y, z) = (terms::<R, C>("x"), terms::<R, C>("y"), terms::<R, C>("z"));
    let e = || &(&(&x - &y) * &x) + &z;
    assert_eq!(ag!(+#((&x - &y) * &x + &z)), e().sum::<0>());
    assert_eq!(ag!(*#((&x - &y) * &x + &z)), e().prod::<0>());
    assert_eq!(ag!(>#((&x - &y) * &x + &z)), e().max::<0>());
    assert_eq!(ag!(<#((&x - &y) * &x + &z)), e().min::<0>());
    assert_eq!(ag!(-#((&x - &y) * &x + &z)), e().reduce_axis::<0>(SubOp));
    assert_eq!(ag!(+#:((&x - &y) * &x + &z)), e().cumsum::<0>());
    assert_eq!(ag!(*#:((&x - &y) * &x + &z)), e().cumprod::<0>());
    assert_eq!(ag!(>#:((&x - &y) * &x + &z)), e().cummax::<0>());
    assert_eq!(ag!(<#:((&x - &y) * &x + &z)), e().cummin::<0>());
    assert_eq!(ag!(-#:((&x - &y) * &x + &z)), e().scan_axis::<0>(SubOp));
    assert_eq!(ag!(+#.((&x - &y) * &x + &z)), e().sum::<1>());
    assert_eq!(ag!(*#.((&x - &y) * &x + &z)), e().prod::<1>());
    assert_eq!(ag!(>#.((&x - &y) * &x + &z)), e().max::<1>());
    assert_eq!(ag!(<#.((&x - &y) * &x + &z)), e().min::<1>());
    assert_eq!(ag!(-#.((&x - &y) * &x + &z)), e().reduce_axis::<1>(SubOp));
    assert_eq!(ag!(+#:.((&x - &y) * &x + &z)), e().cumsum::<1>());
    assert_eq!(ag!(*#:.((&x - &y) * &x + &z)), e().cumprod::<1>());
    assert_eq!(ag!(>#:.((&x - &y) * &x + &z)), e().cummax::<1>());
    assert_eq!(ag!(<#:.((&x - &y) * &x + &z)), e().cummin::<1>());
    assert_eq!(ag!(-#:.((&x - &y) * &x + &z)), e().scan_axis::<1>(SubOp));
}

#[test]
fn every_reduction_and_scan_does_the_same_operations() {
    same_operations::<2, 2>();
    same_operations::<3, 5>();
    same_operations::<5, 2>();
    same_operations::<4, 4>();
}

#[test]
fn rows_without_columns_reduce_to_an_empty_row() {
    let (x, y) = (Array::<f64, 3, 0>::default(), Array::<f64, 3, 0>::default());
    let sums: Array<f64, 1, 0> = ag!(+#((&x - &y) * 2.0));
    assert_eq!(sums, (&(&x - &y) * 2.0).sum::<0>());
}

/// SplitMix64, as in `tests/laws.rs`.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Mostly ordinary values of mixed size, sometimes one that would show a
    /// changed fold order or starting value.
    fn floats<const R: usize, const C: usize>(&mut self) -> Array<f64, R, C> {
        const SPECIAL: [f64; 8] = [
            0.0,
            -0.0,
            1e16,
            -1e16,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        Array::from_fn(|_, _| {
            let n = self.next();
            if n % 16 == 0 {
                SPECIAL[(n / 16 % 8) as usize]
            } else {
                (n % 2000) as f64 / 7.0 - 142.0
            }
        })
    }

    fn ints<const R: usize, const C: usize>(&mut self) -> Array<i64, R, C> {
        Array::from_fn(|_, _| (self.next() % 9) as i64 - 4)
    }
}

/// Same bits, or both NaN: Rust does not say which NaN payload comes out.
fn same_bits<const R: usize, const C: usize>(
    got: Array<f64, R, C>,
    want: Array<f64, R, C>,
    case: &str,
) {
    for (g, w) in got.iter().zip(&want) {
        assert!(
            g.to_bits() == w.to_bits() || (g.is_nan() && w.is_nan()),
            "{case}: {got:?} != {want:?}"
        );
    }
}

fn floats_and_ints<const R: usize, const C: usize>() {
    for seed in 0..200 {
        let mut rng = Rng(seed);
        let (x, y) = (rng.floats::<R, C>(), rng.floats::<R, C>());
        let case = format!("seed {seed} {R}x{C}");
        let e = || &(&(&x - &y) * &x) + &y;
        same_bits(ag!(+#((&x - &y) * &x + &y)), e().sum::<0>(), &case);
        same_bits(ag!(+#.((&x - &y) * &x + &y)), e().sum::<1>(), &case);
        same_bits(ag!(>#(-&x / &y)), (&-&x / &y).max::<0>(), &case);
        same_bits(
            ag!(<#.(&x % &y * 0.5)),
            (&(&x % &y) * 0.5).min::<1>(),
            &case,
        );
        same_bits(ag!(/#:(&x + 1.0)), (&x + 1.0).scan_axis::<0>(Div), &case);
        same_bits(
            ag!(*#:.(&x - &y - 2.0)),
            (&(&x - &y) - 2.0).cumprod::<1>(),
            &case,
        );

        let (a, b) = (rng.ints::<R, C>(), rng.ints::<R, C>());
        assert_eq!(
            ag!(+#(&a * &b - &a)),
            (&(&a * &b) - &a).sum::<0>(),
            "{case}"
        );
        assert_eq!(
            ag!(+#.(-(&a + &b) * 3)),
            (-(&a + &b) * 3).sum::<1>(),
            "{case}"
        );
        assert_eq!(
            ag!(>#:(&a - (&b - &a))),
            (&a - &(&b - &a)).cummax::<0>(),
            "{case}"
        );
    }
}

#[test]
fn floats_match_to_the_bit_and_integers_exactly() {
    floats_and_ints::<2, 2>();
    floats_and_ints::<3, 7>();
    floats_and_ints::<16, 3>();
    floats_and_ints::<9, 17>();
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "overflow")]
fn integer_overflow_still_panics_in_the_elements() {
    let x = Array::from_rows([[i64::MAX, 0], [0, 0]]);
    let _ = ag!(+#(&x + 1));
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "overflow")]
fn integer_overflow_still_panics_in_the_fold() {
    let x = Array::from_rows([[i64::MAX, 0], [1, 0]]);
    let _ = ag!(+#(&x * 1));
}

#[test]
fn borrowed_operands_stay_and_a_lone_operand_is_not_moved() {
    let x = Array::from_rows([[1.0_f64, 2.0], [3.0, 4.0]]);
    let _ = ag!(+#(&x - &x));
    let _ = ag!(+#(x) + >#((x)));
    let _ = ag!(+#(&x));
    let _ = x.clone();
    // Owned operands are taken, as the operator alone would take them.
    let y = x.clone();
    assert_eq!(ag!(+#(y - 1.0)).as_slice(), &[2.0, 4.0]);
    assert_eq!(ag!(+#(x * 2.0)).as_slice(), &[8.0, 12.0]);
}

/// Operands of every accepted spelling, scalars among them.
#[test]
fn names_fields_paths_references_and_scalars() {
    mod scale {
        pub const BY: f64 = 3.0;
    }
    struct Holder {
        values: Array<f64, 2, 2>,
        pair: (Array<f64, 2, 2>, f64),
    }
    let h = Holder {
        values: Array::from_rows([[1.0, 2.0], [3.0, 4.0]]),
        pair: (Array::splat(1.0), 2.0),
    };
    let r = &h.values;
    let unsuffixed = 10.0;
    let k = 2;
    let ints = Array::from_rows([[1_i64, 2], [3, 4]]);
    // A scalar with a type settles the elements' type, as it always did.
    let wide = Array::from_rows([[1.0, 2.0], [3.0, 4.0]]);
    assert_eq!(ag!(+#(&wide - 1.0_f32)).as_slice(), &[2.0, 4.0]);
    assert_eq!(
        ag!(+#(&h.values * scale::BY - &h.pair.0 * h.pair.1)).as_slice(),
        &[8.0, 14.0]
    );
    assert_eq!(ag!(+#(r - r * unsuffixed)).as_slice(), &[-36.0, -54.0]);
    assert_eq!(
        ag!(+#(&ints * k + &ints * (k + 1) % 7)).as_slice(),
        &[13, 23]
    );
}

/// Generic element types and shapes go through the same path.
#[test]
fn works_inside_generic_functions() {
    fn spread<T, const R: usize, const C: usize>(x: &Array<T, R, C>, lo: T) -> Array<T, R, 1>
    where
        T: Clone + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + PartialOrd,
    {
        let shift = Array::<T, R, C>::splat(lo);
        ag!(+#.(x - &shift))
    }
    fn halve<S: Clone + std::ops::Div<Output = S>>(a: S, two: S) -> S {
        ag!((a) / two)
    }
    let x = Array::from_rows([[1, 2], [3, 4]]);
    assert_eq!(spread(&x, 1).as_slice(), &[1, 5]);
    assert_eq!(halve(8, 2), 4);
}

/// Anything with a call, `@`, `~` or a suffix is read the ordinary way, and
/// each operand is still evaluated once, from left to right.
#[test]
fn other_brackets_are_left_alone() {
    let calls = RefCell::new(Vec::new());
    let make = |name: &'static str| {
        calls.borrow_mut().push(name);
        Array::from_rows([[1.0_f64, 2.0], [3.0, 4.0]])
    };
    assert_eq!(
        ag!(+#(make("a") - make("b") * 2.0)).as_slice(),
        &[-4.0, -6.0]
    );
    assert_eq!(*calls.borrow(), ["a", "b"]);

    let x = make("x");
    assert_eq!(ag!(+#(&x @ &x - &x)), (&x.matmul(&x) - &x).sum::<0>());
    assert_eq!(ag!(+#(~&x - &x)), (&x.transpose() - &x).sum::<0>());
    assert_eq!(
        ag!(+#(&x - &x).transpose()),
        (&x - &x).transpose().sum::<0>()
    );
    assert_eq!(
        ag!(>#(+#:x.clone() - &x)),
        (&x.cumsum::<0>() - &x).max::<0>()
    );
    assert_eq!(ag!(~(&x + &x)), (&x + &x).transpose());
}

/// A whole `ag!` call is one loop too.
#[test]
fn a_whole_expression_is_one_loop() {
    let (x, y) = (terms::<1, 3>("x"), terms::<1, 3>("y"));
    assert_eq!(log_of(|| ag!((&x - &y) * &x + &y)), "-*+-*+-*+");
    assert_eq!(log_of(|| &(&(&x - &y) * &x) + &y), "---***+++");
    assert_eq!(ag!((&x - &y) * &x + &y), &(&(&x - &y) * &x) + &y);
    assert_eq!(ag!(((&x - &y) * &x)), &(&x - &y) * &x);
}

fn whole_expressions<const R: usize, const C: usize>() {
    for seed in 0..200 {
        let mut rng = Rng(seed);
        let (x, y) = (rng.floats::<R, C>(), rng.floats::<R, C>());
        let case = format!("seed {seed} {R}x{C}");
        let two = 2.0_f64;
        let e = &(&(&x - &y) * &x) + &y;
        same_bits(ag!((&x - &y) * &x + &y), e.clone(), &case);
        // Owned operands on the left, on the right and on both sides.
        let (a, b) = (x.clone(), y.clone());
        same_bits(ag!((a - &y) * &x + b), e.clone(), &case);
        let (a, b) = (x.clone(), y.clone());
        same_bits(ag!((&x - b) * a + &y), e, &case);
        let a = x.clone();
        same_bits(ag!(a / two % 3.0_f64), &(&x / 2.0) % 3.0, &case);
        same_bits(ag!(-(&x + &y)), -(&x + &y), &case);
        same_bits(ag!(&y * -(-&x)), &y * &-(-&x), &case);

        let (a, b) = (rng.ints::<R, C>(), rng.ints::<R, C>());
        assert_eq!(ag!(&a * &b - &a * 3), &(&a * &b) - &(&a * 3), "{case}");
        assert_eq!(ag!(&a - (&b - &a)), &a - &(&b - &a), "{case}");
        assert_eq!(ag!(--&a), a, "{case}");
        assert_eq!(ag!(+#(&b * -(-&a))), (&b * &a).sum::<0>(), "{case}");
    }
}

#[test]
fn whole_expressions_match_the_methods() {
    whole_expressions::<2, 2>();
    whole_expressions::<4, 1>();
    whole_expressions::<3, 7>();
    whole_expressions::<16, 3>();
    whole_expressions::<9, 17>();
}

/// A bracket inside a longer expression is one loop, whatever stands beside it.
#[test]
fn a_bracket_in_a_longer_expression_is_one_loop() {
    let (x, y) = (terms::<1, 3>("x"), terms::<1, 3>("y"));
    let z = terms::<3, 1>("z");
    let methods = &(&(&x - &y) * &x) + &y;
    assert_eq!(log_of(|| ag!(~((&x - &y) * &x + &y))), "-*+-*+-*+");
    assert_eq!(ag!(~((&x - &y) * &x + &y)), methods.transpose());
    // On either side of `@`: the bracket first, then the product.
    assert_eq!(log_of(|| ag!(((&x - &y) * &x) @ z)), "-*-*-**+*+*+");
    assert_eq!(ag!(((&x - &y) * &x + &y) @ z), methods.matmul(&z));
    assert_eq!(ag!(z @ ((&x - &y) * &x + &y)), z.matmul(&methods));
    // Before a call, and under a reduction that has to wait for it.
    assert_eq!(ag!(((&x - &y) * &x + &y).transpose()), methods.transpose());
    assert_eq!(
        ag!(+#((&x - &y) * &x + &y).transpose()),
        methods.transpose().sum::<0>()
    );
    // As an argument, a tuple item and next to another symbol.
    assert_eq!(ag!(z.matmul(&((&x - &y) * &x + &y))), z.matmul(&methods));
    assert_eq!(ag!((((&x - &y) * &x + &y), 1)), (methods.clone(), 1));
}

fn inner_brackets<const R: usize, const C: usize>() {
    for seed in 0..100 {
        let mut rng = Rng(seed);
        let (x, y) = (rng.floats::<R, C>(), rng.floats::<R, C>());
        let z = rng.floats::<C, 4>();
        let case = format!("seed {seed} {R}x{C}");
        let e = &(&(&x - &y) * &x) + &y;
        same_bits(ag!(~((&x - &y) * &x + &y)), e.transpose(), &case);
        same_bits(ag!(((&x - &y) * &x + &y) @ z), e.matmul(&z), &case);
        same_bits(
            ag!(~z @ ~(-&x * 2.0 - &y)),
            {
                let left = &(-&x * 2.0) - &y;
                z.transpose().matmul(&left.transpose())
            },
            &case,
        );
        // An owned operand is moved into the bracket, as it always was.
        let a = x.clone();
        same_bits(ag!(((a - &y) * &x + &y) @ z), e.matmul(&z), &case);
        // Beside a call the bracket is an array and the rest is as before.
        same_bits(
            ag!((&x * &y - &x) / x.clone().map({ |v| v + 1.0 })),
            &(&(&x * &y) - &x) / &x.clone().map(|v| v + 1.0),
            &case,
        );
    }
}

#[test]
fn inner_brackets_match_the_methods() {
    inner_brackets::<2, 2>();
    inner_brackets::<1, 5>();
    inner_brackets::<16, 3>();
    inner_brackets::<9, 17>();
}

/// The brackets that are not arrays keep their value and type.
#[test]
fn inner_brackets_of_plain_values_stay_plain() {
    let x = Array::from_rows([[1, 2], [3, 4]]);
    let (r, k) = (1_usize, 2_i32);
    assert_eq!(ag!((k * 3 - 1).pow(2)), 25);
    assert_eq!(ag!(x[((r * 2 - 1), (r + 1 - 2))]), 3);
    assert_eq!(ag!(~x * (k * 2 + 1)), &x.transpose() * 5);
}

/// Each bracket is read on its own, so 40 of them stay within Rust's default
/// limit of 128 macro steps. It used to stop at 10.
#[test]
fn many_brackets_fit_the_default_recursion_limit() {
    let (a, b) = (2_i64, 3);
    #[rustfmt::skip]
    let sum = ag!(
        (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b)
        + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b)
        + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b)
        + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b)
        + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b) + (a * b)
    );
    assert_eq!(sum, 240);
}

/// No new array is made when the leftmost operand is owned.
///
/// This is `Vec`'s in-place `collect`, which std performs but does not promise.
/// If this fails on a new compiler, results are still right, only slower.
#[test]
fn an_owned_leftmost_operand_gives_its_storage_to_the_result() {
    let y = Array::<f64, 5, 7>::splat(3.0);
    let x = Array::<f64, 5, 7>::from_fn(|r, c| (r * c) as f64);
    let at = x.as_slice().as_ptr();
    let z = ag!((x - &y) * &y + 1.0);
    assert_eq!(z.as_slice().as_ptr(), at);
    let z = ag!(+#:(z * 2.0 - &y));
    assert_eq!(z.as_slice().as_ptr(), at);
}

#[test]
fn whole_expressions_of_plain_values_stay_plain() {
    let (a, b, c) = (2.0_f64, 3.0, 4);
    assert_eq!(ag!(a + b * a), 8.0);
    assert_eq!(ag!((c - 1) * c % 5), 2);
    assert_eq!(ag!(-a - b), -5.0);
    let (s, t) = (String::from("a"), String::from("b"));
    assert_eq!(ag!(s + &t + "c"), "abc");
}

/// An element type without `Clone` keeps the operators it has when owned.
#[test]
fn owned_elements_need_not_be_clone() {
    #[derive(Debug, PartialEq)]
    struct Token(i32);
    impl std::ops::Neg for Token {
        type Output = Token;
        fn neg(self) -> Token {
            Token(-self.0)
        }
    }
    let x = Array::from_rows([[Token(1), Token(2)]]);
    assert_eq!(ag!(--x), Array::from_rows([[Token(1), Token(2)]]));
}

/// The element type and the shape still flow both ways.
#[test]
fn whole_expressions_infer_shapes_and_literals() {
    fn blend<T, const R: usize, const C: usize>(
        x: &Array<T, R, C>,
        y: &Array<T, R, C>,
    ) -> Array<T, R, C>
    where
        T: Clone + Add<Output = T> + Sub<Output = T> + Mul<Output = T>,
    {
        ag!((x - y) * x + y)
    }
    let x = Array::from_rows([[1, 2], [3, 4]]);
    let ones = Array::splat(1);
    assert_eq!(blend(&x, &ones).as_slice(), &[1, 3, 7, 13]);
    let zeros = Array::splat(0);
    let got: Array<i32, 2, 2> = ag!(&x * &x - &zeros);
    assert_eq!(got.as_slice(), &[1, 4, 9, 16]);
    let literals = Array::from_rows([[1.0, 2.0]]);
    assert_eq!(ag!(&literals * 2.0_f32 + 1.0).as_slice(), &[3.0, 5.0]);
}

/// The elements of an array of bare literals have no type yet when the macro
/// is read. Such code compiles with the operators, so it must with `ag!`.
#[test]
fn whole_expressions_of_untyped_literals() {
    let x = Array::from_rows([[1, 2], [3, 4]]);
    let less = Array::from_rows([[0, 3], [8, 15]]);
    assert_eq!(ag!(&x * &x - 1), less);
    assert_eq!(ag!(&x - -1), Array::from_rows([[2, 3], [4, 5]]));
    let y = Array::from_rows([[1.0, 2.0], [3.0, 4.0]]);
    assert_eq!(ag!((&y - &y) * 2.0), Array::splat(0.0));
    let k = 2;
    assert_eq!(ag!(-k * 3 - -1), -5);
}

/// Column scans give the running left fold of each column, on both sides of
/// the point where two-row arrays switch to exact row slices, including arrays
/// with no columns.
fn column_scan_shapes<const R: usize, const C: usize>() {
    let x = Array::<i64, R, C>::from_fn(|r, c| (r * 7 + c * 3) as i64 - 11);
    let y = Array::<i64, R, C>::from_fn(|r, c| (r + c * 5) as i64 - 4);
    let value = |r: usize, c: usize| {
        let (a, b) = (x[(r, c)], y[(r, c)]);
        (a - b) * a + b
    };
    let mut sums: Vec<i64> = Vec::new();
    let mut differences: Vec<i64> = Vec::new();
    for r in 0..R {
        for c in 0..C {
            let v = value(r, c);
            if r == 0 {
                sums.push(v);
                differences.push(v);
            } else {
                let above = (r - 1) * C + c;
                sums.push(sums[above] + v);
                differences.push(differences[above] - v);
            }
        }
    }
    assert_eq!(ag!(+#:((&x - &y) * &x + &y)).as_slice(), sums, "{R}x{C}");
    assert_eq!(
        ag!(-#:((&x - &y) * &x + &y)).as_slice(),
        differences,
        "{R}x{C}"
    );
}

#[test]
fn column_scans_fold_each_column_from_the_top() {
    column_scan_shapes::<2, 0>();
    column_scan_shapes::<2, 1>();
    column_scan_shapes::<2, 15>();
    column_scan_shapes::<2, 16>();
    column_scan_shapes::<2, 17>();
    column_scan_shapes::<3, 0>();
    column_scan_shapes::<3, 1>();
    column_scan_shapes::<5, 7>();
    column_scan_shapes::<20, 17>();
}

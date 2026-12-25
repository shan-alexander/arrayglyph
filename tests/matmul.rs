//! `matmul` against the kernel it replaced, which stays here as the reference.

use std::ops::{Add, Mul};

use arrayglyph::Array;

/// One dot product per element of the result, adding in order of `c`.
fn reference<T, const R: usize, const C: usize, const K: usize>(
    a: &Array<T, R, C>,
    b: &Array<T, C, K>,
) -> Array<T, R, K>
where
    T: Clone + Default + Add<Output = T> + Mul<Output = T>,
{
    Array::from_fn(|r, k| {
        (0..C).fold(T::default(), |acc, c| {
            acc + a[(r, c)].clone() * b[(c, k)].clone()
        })
    })
}

/// An element that writes down what was done to it, in order.
#[derive(Debug, Clone, Default, PartialEq)]
struct Term(String);

impl Add for Term {
    type Output = Term;
    fn add(self, rhs: Term) -> Term {
        Term(format!("({} + {})", self.0, rhs.0))
    }
}

impl Mul for Term {
    type Output = Term;
    fn mul(self, rhs: Term) -> Term {
        Term(format!("{}*{}", self.0, rhs.0))
    }
}

/// Floats that would show a changed order or starting value.
const SPECIAL: [f64; 11] = [
    1.0,
    -0.0,
    0.0,
    1e16,
    -1e16,
    0.1,
    f64::MAX,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    -3.5,
];

/// Same bits, or both NaN: which NaN payload comes out is not specified by
/// Rust, even for one fixed order of operations.
fn assert_same_floats(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            g.to_bits() == w.to_bits() || (g.is_nan() && w.is_nan()),
            "element {i}: {g:?} != {w:?}"
        );
    }
}

fn shape<const R: usize, const C: usize, const K: usize>() {
    // The same operations on each element, in the same order.
    let a = Array::<Term, R, C>::from_fn(|r, c| Term(format!("a{r}.{c}")));
    let b = Array::<Term, C, K>::from_fn(|r, c| Term(format!("b{r}.{c}")));
    assert_eq!(a.matmul(&b), reference(&a, &b), "{R}x{C}x{K}");

    let a = Array::<i64, R, C>::from_fn(|r, c| (r * 31 + c * 17) as i64 % 23 - 11);
    let b = Array::<i64, C, K>::from_fn(|r, c| (r * 13 + c * 29) as i64 % 19 - 9);
    assert_eq!(a.matmul(&b), reference(&a, &b), "{R}x{C}x{K}");

    // Each start puts the special values in different places.
    for start in 0..SPECIAL.len() {
        let at = |i: usize| SPECIAL[(start + i) % SPECIAL.len()];
        let a = Array::<f64, R, C>::from_fn(|r, c| at(r * 3 + c));
        let b = Array::<f64, C, K>::from_fn(|r, c| at(r + c * 7));
        assert_same_floats(a.matmul(&b).as_slice(), reference(&a, &b).as_slice());
        // Negative zeros only: the sum still starts from +0.0.
        let z = Array::<f64, R, C>::splat(-0.0);
        let p = Array::<f64, C, K>::splat(at(0).abs());
        assert_same_floats(z.matmul(&p).as_slice(), reference(&z, &p).as_slice());
    }
}

#[test]
fn matches_the_reference_on_both_loop_orders() {
    // Small or one-column results keep dot products; the rest run along rows.
    shape::<1, 1, 1>();
    shape::<2, 2, 2>();
    shape::<3, 3, 3>();
    shape::<4, 4, 4>();
    shape::<1, 9, 1>();
    shape::<9, 1, 9>();
    shape::<1, 7, 6>();
    shape::<7, 6, 1>();
    shape::<3, 3, 4>();
    shape::<4, 3, 3>();
    shape::<3, 4, 3>();
    shape::<8, 13, 11>();
    shape::<17, 5, 32>();
}

#[test]
fn empty_shapes() {
    shape::<0, 3, 4>();
    shape::<3, 0, 4>();
    shape::<3, 4, 0>();
    shape::<0, 0, 0>();
    shape::<5, 0, 1>();
    // No terms at all: every element is the default.
    let p = Array::<f64, 4, 0>::splat(1.0).matmul(&Array::<f64, 0, 5>::splat(1.0));
    assert_same_floats(p.as_slice(), &[0.0; 20]);
}

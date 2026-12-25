//! Matrix product: the kernel in the crate against the one it replaced.
//!
//! ```text
//! cargo bench --bench versions --bench matmul
//! ```
//!
//! For each shape and element type both kernels run alternately, so that a
//! busy machine slows them alike, and the fastest sample of each is kept.
//! No benchmark crate is used.

use std::hint::black_box;
use std::time::Instant;

use arrayglyph::Array;

/// The kernel before the loop order changed: one dot product per element of
/// the result, walking down a column of `b`.
fn old<T, const R: usize, const C: usize, const K: usize>(
    a: &Array<T, R, C>,
    b: &Array<T, C, K>,
) -> Array<T, R, K>
where
    T: Clone + Default + std::ops::Add<Output = T> + std::ops::Mul<Output = T>,
{
    let (x, y) = (a.as_slice(), b.as_slice());
    Array::from_fn(|r, k| {
        (0..C).fold(T::default(), |acc, c| {
            acc + x[r * C + c].clone() * y[c * K + k].clone()
        })
    })
}

/// Nanoseconds per call for one sample of `calls` calls.
fn sample<O>(calls: u32, f: &mut impl FnMut() -> O) -> f64 {
    let start = Instant::now();
    for _ in 0..calls {
        black_box(f());
    }
    start.elapsed().as_secs_f64() * 1e9 / f64::from(calls)
}

fn row<const R: usize, const C: usize, const K: usize>(name: &str) {
    let a = Array::<f64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as f64 * 0.5);
    let b = Array::<f64, C, K>::from_fn(|r, c| ((r * 13 + c * 29) % 89) as f64 * 0.25);
    let ai = Array::<i64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as i64);
    let bi = Array::<i64, C, K>::from_fn(|r, c| ((r * 13 + c * 29) % 89) as i64);
    compare(
        name,
        "f64",
        (R, C, K),
        || old(black_box(&a), black_box(&b)),
        || black_box(&a).matmul(black_box(&b)),
    );
    compare(
        name,
        "i64",
        (R, C, K),
        || old(black_box(&ai), black_box(&bi)),
        || black_box(&ai).matmul(black_box(&bi)),
    );
}

fn compare<O>(
    name: &str,
    ty: &str,
    (r, c, k): (usize, usize, usize),
    mut before: impl FnMut() -> O,
    mut after: impl FnMut() -> O,
) {
    // Enough calls per sample that the clock's own cost does not matter.
    let calls = (2_000_000 / (r * c * k + 50)).max(1) as u32;
    let samples = if r * c * k > 10_000_000 { 15 } else { 60 };
    let (mut old_ns, mut new_ns) = (f64::MAX, f64::MAX);
    for _ in 0..samples {
        old_ns = old_ns.min(sample(calls, &mut before));
        new_ns = new_ns.min(sample(calls, &mut after));
    }
    println!(
        "| {name} | {r}×{c} · {c}×{k} | {ty} | {} | {} | {:.2}× |",
        time(old_ns),
        time(new_ns),
        old_ns / new_ns
    );
}

fn time(ns: f64) -> String {
    match ns {
        n if n >= 1e6 => format!("{:.2} ms", n / 1e6),
        n if n >= 1e3 => format!("{:.2} µs", n / 1e3),
        n => format!("{n:.1} ns"),
    }
}

fn main() {
    println!("| shape | sizes | type | before | after | before ÷ after |");
    println!("|---|---|---|---|---|---|");
    row::<1, 1, 1>("tiny");
    row::<2, 2, 2>("tiny");
    row::<3, 3, 3>("tiny");
    row::<4, 4, 4>("tiny");
    row::<5, 5, 5>("tiny");
    row::<8, 8, 8>("small");
    row::<16, 16, 16>("small");
    row::<64, 64, 64>("medium");
    row::<200, 200, 200>("large");
    row::<512, 512, 512>("large");
    row::<1, 200, 1>("dot product");
    row::<200, 200, 1>("matrix × column");
    row::<1, 200, 200>("row × matrix");
    row::<200, 1, 200>("outer product");
    row::<200, 200, 3>("narrow result");
    row::<3, 200, 200>("short result");
}

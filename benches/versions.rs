//! This version against commit 27fdea6 on the same work, with a hand-written
//! loop beside both.
//!
//! ```text
//! cargo bench --bench versions --bench matmul
//! ```
//!
//! "Before" is what 27fdea6 ran: it had no `ag!`, so the work is written
//! with its methods, one array per operator. Its operators on two borrowed
//! arrays were `zip_with`, and its reductions and scans are the ones still in
//! the crate, so both are called here. The three take turns, so that a busy
//! machine slows them alike, and the fastest sample of each is kept. The
//! three results are checked to be identical first. The matrix product is in
//! `benches/matmul.rs`.

use std::hint::black_box;
use std::time::Instant;

use arrayglyph::op::{Add, Mul, Sub};
use arrayglyph::{Array, ag};

/// `(x - y) * x + y` as 27fdea6 evaluated it.
fn before<const R: usize, const C: usize>(
    x: &Array<f64, R, C>,
    y: &Array<f64, R, C>,
) -> Array<f64, R, C> {
    x.zip_with(y, Sub).zip_with(x, Mul).zip_with(y, Add)
}

/// `(x - y) * x + y` for one element, for the hand-written loops.
#[inline]
fn f(a: f64, b: f64) -> f64 {
    (a - b) * a + b
}

fn hand_down<const R: usize, const C: usize>(
    x: &Array<f64, R, C>,
    y: &Array<f64, R, C>,
) -> Vec<f64> {
    let (x, y) = (x.as_slice(), y.as_slice());
    let mut acc: Vec<f64> = x[..C].iter().zip(&y[..C]).map(|(&a, &b)| f(a, b)).collect();
    for (xr, yr) in x.chunks_exact(C).zip(y.chunks_exact(C)).skip(1) {
        for ((s, &a), &b) in acc.iter_mut().zip(xr).zip(yr) {
            *s += f(a, b);
        }
    }
    acc
}

fn hand_along<const R: usize, const C: usize>(
    x: &Array<f64, R, C>,
    y: &Array<f64, R, C>,
) -> Vec<f64> {
    let rows = x
        .as_slice()
        .chunks_exact(C)
        .zip(y.as_slice().chunks_exact(C));
    rows.map(|(xr, yr)| {
        let first = f(xr[0], yr[0]);
        xr[1..]
            .iter()
            .zip(&yr[1..])
            .fold(first, |s, (&a, &b)| s + f(a, b))
    })
    .collect()
}

fn hand_running<const R: usize, const C: usize>(
    x: &Array<f64, R, C>,
    y: &Array<f64, R, C>,
) -> Vec<f64> {
    let pairs = x.as_slice().iter().zip(y.as_slice());
    let mut data: Vec<f64> = pairs.map(|(&a, &b)| f(a, b)).collect();
    for r in 1..R {
        let (above, below) = data.split_at_mut(r * C);
        for (s, &prev) in below[..C].iter_mut().zip(&above[(r - 1) * C..]) {
            *s += prev;
        }
    }
    data
}

fn hand_each<const R: usize, const C: usize>(
    x: &Array<f64, R, C>,
    y: &Array<f64, R, C>,
) -> Vec<f64> {
    let pairs = x.as_slice().iter().zip(y.as_slice());
    pairs.map(|(&a, &b)| f(a, b)).collect()
}

fn hand_range<const R: usize, const C: usize>(x: &Array<f64, R, C>) -> Vec<f64> {
    let x = x.as_slice();
    let (mut high, mut low) = (x[..C].to_vec(), x[..C].to_vec());
    for row in x.chunks_exact(C).skip(1) {
        for ((h, l), &v) in high.iter_mut().zip(&mut low).zip(row) {
            *h = h.max(v);
            *l = l.min(v);
        }
    }
    high.iter().zip(&low).map(|(h, l)| h - l).collect()
}

/// Nanoseconds per call for one sample of `calls` calls.
fn sample<O>(calls: u32, f: &mut impl FnMut() -> O) -> f64 {
    let start = Instant::now();
    for _ in 0..calls {
        black_box(f());
    }
    start.elapsed().as_secs_f64() * 1e9 / f64::from(calls)
}

fn time(ns: f64) -> String {
    match ns {
        n if n >= 1e6 => format!("{:.2} ms", n / 1e6),
        n if n >= 1e3 => format!("{:.2} µs", n / 1e3),
        n => format!("{n:.1} ns"),
    }
}

fn compare<A, B, H>(
    name: &str,
    (r, c): (usize, usize),
    mut old: impl FnMut() -> A,
    mut new: impl FnMut() -> B,
    mut hand: impl FnMut() -> H,
) {
    // Enough calls per sample that the clock's own cost does not matter.
    let calls = (1_000_000 / (r * c + 50)).max(1) as u32;
    let samples = 40;
    let (mut old_ns, mut new_ns, mut hand_ns) = (f64::MAX, f64::MAX, f64::MAX);
    for _ in 0..samples {
        old_ns = old_ns.min(sample(calls, &mut old));
        new_ns = new_ns.min(sample(calls, &mut new));
        hand_ns = hand_ns.min(sample(calls, &mut hand));
    }
    println!(
        "| `{name}` | {r}×{c} | {} | {} | {} | {:.2}× |",
        time(old_ns),
        time(new_ns),
        time(hand_ns),
        old_ns / new_ns
    );
}

fn size<const R: usize, const C: usize>() {
    // Values that round, so a different order of additions would show.
    let x = Array::<f64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as f64 * 0.1);
    let y = Array::<f64, R, C>::from_fn(|r, c| ((r * 13 + c * 29) % 89) as f64 * 0.3);
    let (x, y) = (&x, &y);
    let shape = (R, C);

    assert_eq!(before(x, y).sum::<0>(), ag!(+#((x - y) * x + y)));
    assert_eq!(ag!(+#((x - y) * x + y)).as_slice(), hand_down(x, y));
    assert_eq!(before(x, y).sum::<1>(), ag!(+#.((x - y) * x + y)));
    assert_eq!(ag!(+#.((x - y) * x + y)).as_slice(), hand_along(x, y));
    assert_eq!(before(x, y).cumsum::<0>(), ag!(+#:((x - y) * x + y)));
    assert_eq!(ag!(+#:((x - y) * x + y)).as_slice(), hand_running(x, y));
    assert_eq!(before(x, y), ag!((x - y) * x + y));
    assert_eq!(before(x, y).as_slice(), hand_each(x, y));
    let range = ag!(>#x - <#x);
    assert_eq!(x.max::<0>().zip_with(&x.min::<0>(), Sub), range);
    assert_eq!(range.as_slice(), hand_range(x));

    compare(
        "+#((x - y) * x + y)",
        shape,
        || before(black_box(x), black_box(y)).sum::<0>(),
        || {
            let (x, y) = (black_box(x), black_box(y));
            ag!(+#((x - y) * x + y))
        },
        || hand_down(black_box(x), black_box(y)),
    );
    compare(
        "+#.((x - y) * x + y)",
        shape,
        || before(black_box(x), black_box(y)).sum::<1>(),
        || {
            let (x, y) = (black_box(x), black_box(y));
            ag!(+#.((x - y) * x + y))
        },
        || hand_along(black_box(x), black_box(y)),
    );
    compare(
        "+#:((x - y) * x + y)",
        shape,
        || before(black_box(x), black_box(y)).cumsum::<0>(),
        || {
            let (x, y) = (black_box(x), black_box(y));
            ag!(+#:((x - y) * x + y))
        },
        || hand_running(black_box(x), black_box(y)),
    );
    compare(
        "(x - y) * x + y",
        shape,
        || before(black_box(x), black_box(y)),
        || {
            let (x, y) = (black_box(x), black_box(y));
            ag!((x - y) * x + y)
        },
        || hand_each(black_box(x), black_box(y)),
    );
    compare(
        ">#x - <#x",
        shape,
        || {
            let x = black_box(x);
            x.max::<0>().zip_with(&x.min::<0>(), Sub)
        },
        || {
            let x = black_box(x);
            ag!(>#x - <#x)
        },
        || hand_range(black_box(x)),
    );
}

/// Whole expressions, against the same operators written without `ag!`.
///
/// Unlike `compare`, each way runs on its own. On arrays of several megabytes
/// the versions otherwise trade memory with the operating system on every
/// turn, and that costs more than the arithmetic.
fn whole<const R: usize, const C: usize>() {
    let x = Array::<f64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as f64 * 0.1);
    let y = Array::<f64, R, C>::from_fn(|r, c| ((r * 13 + c * 29) % 89) as f64 * 0.3);
    let y = &y;
    let calls = (1_000_000 / (R * C + 50)).max(1);

    let lent = |f: &dyn Fn(&Array<f64, R, C>) -> Array<f64, R, C>| {
        let samples = (0..40).map(|_| sample(calls as u32, &mut || f(black_box(&x))));
        samples.fold(f64::MAX, f64::min)
    };
    // The copies that are given away are made before the clock starts.
    let given = |f: &dyn Fn(Array<f64, R, C>) -> Array<f64, R, C>| {
        let samples = (0..40).map(|_| {
            let mut copies = vec![x.clone(); calls].into_iter();
            sample(calls as u32, &mut || {
                f(black_box(copies.next().expect("one copy per call")))
            })
        });
        samples.fold(f64::MAX, f64::min)
    };
    let row = |name: &str, operators: f64, fused: f64| {
        println!(
            "| `{name}` | {R}×{C} | {} | {} | {:.2}× |",
            time(operators),
            time(fused),
            operators / fused
        );
    };
    row(
        "(&x - &y) * &x + &y",
        lent(&|x| &(x - y) * x + y),
        lent(&|x| ag!((x - y) * x + y)),
    );
    row(
        "(x - &y) * &y + &y",
        given(&|x| (x - y) * y + y),
        given(&|x| ag!((x - y) * y + y)),
    );
    row(
        "x * 2.0 + 1.0",
        given(&|x| x * 2.0 + 1.0),
        given(&|x| ag!(x * 2.0 + 1.0)),
    );
}

/// A bracket inside a longer expression, against the same operators and
/// methods written without `ag!`.
fn inside<const R: usize, const C: usize>() {
    let x = Array::<f64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as f64 * 0.1);
    let y = Array::<f64, R, C>::from_fn(|r, c| ((r * 13 + c * 29) % 89) as f64 * 0.3);
    let z = Array::<f64, C, 2>::from_fn(|r, c| (r + c) as f64 * 0.7);
    let calls = (1_000_000 / (R * C + 50)).max(1) as u32;
    let row = |name: &str, methods: f64, fused: f64| {
        println!(
            "| `{name}` | {R}×{C} | {} | {} | {:.2}× |",
            time(methods),
            time(fused),
            methods / fused
        );
    };

    let (mut methods, mut fused) = (f64::MAX, f64::MAX);
    assert!(ag!(~((&x - &y) * &x + &y)) == (&(&(&x - &y) * &x) + &y).transpose());
    for _ in 0..40 {
        methods = methods.min(sample(calls, &mut || {
            let (x, y) = (black_box(&x), black_box(&y));
            (&(x - y) * x + y).transpose()
        }));
    }
    for _ in 0..40 {
        fused = fused.min(sample(calls, &mut || {
            let (x, y) = (black_box(&x), black_box(&y));
            ag!(~((x - y) * x + y))
        }));
    }
    row("~((&x - &y) * &x + &y)", methods, fused);

    let (mut methods, mut fused) = (f64::MAX, f64::MAX);
    assert!(ag!(((&x - &y) * &x + &y) @ z) == (&(&(&x - &y) * &x) + &y).matmul(&z));
    for _ in 0..40 {
        methods = methods.min(sample(calls, &mut || {
            let (x, y) = (black_box(&x), black_box(&y));
            (&(x - y) * x + y).matmul(&z)
        }));
    }
    for _ in 0..40 {
        fused = fused.min(sample(calls, &mut || {
            let (x, y) = (black_box(&x), black_box(&y));
            ag!(((x - y) * x + y) @ z)
        }));
    }
    row("((&x - &y) * &x + &y) @ z", methods, fused);
}

/// `~x` on its own, against a copy of the same array, which is the least a
/// transpose can cost.
fn transposed<const R: usize, const C: usize>() {
    let x = Array::<f64, R, C>::from_fn(|r, c| ((r * 31 + c * 17) % 97) as f64 * 0.1);
    let calls = (1_000_000 / (R * C + 50)).max(1) as u32;
    let (mut copy, mut t) = (f64::MAX, f64::MAX);
    for _ in 0..40 {
        copy = copy.min(sample(calls, &mut || black_box(&x).clone()));
        t = t.min(sample(calls, &mut || black_box(&x).transpose()));
    }
    println!("| `~x` | {R}×{C} | {} | {} |", time(copy), time(t));
}

/// `broadcast` from a row, a column, a single element, and the same shape.
fn broadcast<const R: usize, const C: usize>() {
    let row = Array::<f64, 1, C>::from_fn(|_, c| c as f64 * 0.5);
    let col = Array::<f64, R, 1>::from_fn(|r, _| r as f64 * 0.25);
    let one = Array::<f64, 1, 1>::splat(3.0);
    let all = Array::<f64, R, C>::from_fn(|r, c| (r + c) as f64 * 0.1);
    assert_eq!(row.broadcast::<R, C>(), Array::from_fn(|_, c| row[(0, c)]));
    assert_eq!(col.broadcast::<R, C>(), Array::from_fn(|r, _| col[(r, 0)]));
    assert_eq!(one.broadcast::<R, C>(), Array::splat(3.0));
    assert_eq!(all.broadcast::<R, C>(), all);
    let calls = (1_000_000 / (R * C + 50)).max(1) as u32;
    let mut best = [f64::MAX; 4];
    for _ in 0..20 {
        best[0] = best[0].min(sample(calls, &mut || black_box(&row).broadcast::<R, C>()));
        best[1] = best[1].min(sample(calls, &mut || black_box(&col).broadcast::<R, C>()));
        best[2] = best[2].min(sample(calls, &mut || black_box(&one).broadcast::<R, C>()));
        best[3] = best[3].min(sample(calls, &mut || black_box(&all).broadcast::<R, C>()));
    }
    println!(
        "| {R}×{C} | {} | {} | {} | {} |",
        time(best[0]),
        time(best[1]),
        time(best[2]),
        time(best[3])
    );
}

fn main() {
    println!("| work | size | 27fdea6 | now | hand loop | 27fdea6 ÷ now |");
    println!("|---|---|---|---|---|---|");
    size::<4, 4>();
    size::<100, 10>();
    size::<1000, 100>();
    size::<100_000, 20>();

    println!("\n| whole expression | size | operators | ag! | operators ÷ ag! |");
    println!("|---|---|---|---|---|");
    whole::<4, 4>();
    whole::<100, 10>();
    whole::<1000, 100>();
    whole::<100_000, 20>();

    println!(
        "
| bracket in a longer expression | size | methods | ag! | methods ÷ ag! |"
    );
    println!("|---|---|---|---|---|");
    inside::<4, 4>();
    inside::<100, 10>();
    inside::<1000, 100>();
    inside::<100_000, 20>();

    println!("\n| transpose | size | copy | transpose |");
    println!("|---|---|---|---|");
    transposed::<4, 4>();
    transposed::<100, 10>();
    transposed::<1000, 100>();
    transposed::<100_000, 20>();
    transposed::<20, 100_000>();
    transposed::<2000, 2000>();

    println!("\n| broadcast to | from 1×C | from R×1 | from 1×1 | from R×C |");
    println!("|---|---|---|---|---|");
    broadcast::<3, 3>();
    broadcast::<4, 4>();
    broadcast::<10, 10>();
    broadcast::<100, 10>();
    broadcast::<10, 100>();
    broadcast::<1000, 100>();
    broadcast::<100_000, 20>();
    broadcast::<20, 100_000>();
}

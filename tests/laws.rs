//! Laws that should hold for any data, checked on seeded random inputs.
//!
//! Every case comes from a fixed seed, so a failure names the case and
//! happens again on the next run.

use arrayglyph::op::{Div, Sub};
use arrayglyph::printer::{
    Expr, Style, glyph_to_rust, glyph_to_rust_with, glyph_to_symbols, rust_to_glyph,
    symbols_to_glyph,
};
use arrayglyph::{Array, ag};

/// Cases per law and shape.
const CASES: u64 = 64;

/// SplitMix64: small, seeded, and good enough to pick test data.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`.
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Small integers, so that no sum or product in these tests overflows.
    fn ints<const R: usize, const C: usize>(&mut self) -> Array<i64, R, C> {
        Array::from_fn(|_, _| self.below(9) as i64 - 4)
    }

    /// Quarters from -16 to 16 without zero, so that division is finite.
    fn floats<const R: usize, const C: usize>(&mut self) -> Array<f64, R, C> {
        Array::from_fn(|_, _| {
            let x = self.below(128) as f64 / 4.0 - 16.0;
            if x >= 0.0 { x + 0.25 } else { x }
        })
    }
}

/// `reduce` is the last column of `scan` along the rows.
fn reduce_ends_the_row_scan<const R: usize, const C: usize>() {
    for seed in 0..CASES {
        let x = Rng(seed).floats::<R, C>();
        for (name, reduced, scanned) in [
            ("+", ag!(+#.x), ag!(+#:.x)),
            ("*", ag!(*#.x), ag!(*#:.x)),
            (">", ag!(>#.x), ag!(>#:.x)),
            ("<", ag!(<#.x), ag!(<#:.x)),
            ("-", ag!(-#.x), ag!(-#:.x)),
            ("/", ag!(/#.x), ag!(/#:.x)),
        ] {
            let last = Array::<f64, R, 1>::from_fn(|r, _| scanned[(r, C - 1)]);
            assert_eq!(reduced, last, "{name}#. seed {seed} {R}x{C}");
        }
    }
}

/// `reduce` is the last row of `scan` down the columns.
fn reduce_ends_the_column_scan<const R: usize, const C: usize>() {
    for seed in 0..CASES {
        let x = Rng(seed).floats::<R, C>();
        for (name, reduced, scanned) in [
            ("+", ag!(+#x), ag!(+#:x)),
            ("*", ag!(*#x), ag!(*#:x)),
            (">", ag!(>#x), ag!(>#:x)),
            ("<", ag!(<#x), ag!(<#:x)),
            ("-", ag!(-#x), ag!(-#:x)),
            ("/", ag!(/#x), ag!(/#:x)),
        ] {
            let last = Array::<f64, 1, C>::from_fn(|_, c| scanned[(R - 1, c)]);
            assert_eq!(reduced, last, "{name}# seed {seed} {R}x{C}");
        }
    }
}

#[test]
fn a_reduction_is_the_last_step_of_its_scan() {
    reduce_ends_the_row_scan::<1, 2>();
    reduce_ends_the_row_scan::<1, 9>();
    reduce_ends_the_row_scan::<4, 3>();
    reduce_ends_the_row_scan::<6, 6>();
    reduce_ends_the_column_scan::<2, 1>();
    reduce_ends_the_column_scan::<9, 1>();
    reduce_ends_the_column_scan::<4, 3>();
    reduce_ends_the_column_scan::<6, 6>();
}

/// Laws of `~` and `@`, and the product against its textbook definition.
fn transpose_and_product<const R: usize, const C: usize, const K: usize>() {
    for seed in 0..CASES {
        let mut rng = Rng(seed);
        let a = rng.ints::<R, C>();
        let b = rng.ints::<C, K>();
        let case = format!("seed {seed} {R}x{C}x{K}");
        assert_eq!(ag!(~~a), a, "{case}");
        assert_eq!(ag!(~(a @ b)), ag!(~b @ ~a), "{case}");
        let textbook =
            Array::<i64, R, K>::from_fn(|r, k| (0..C).map(|c| a[(r, c)] * b[(c, k)]).sum());
        assert_eq!(ag!(a @ b), textbook, "{case}");

        // Floats add in the same order, so they match to the last bit.
        let a = rng.floats::<R, C>();
        let b = rng.floats::<C, K>();
        let textbook = Array::<f64, R, K>::from_fn(|r, k| {
            (0..C).fold(0.0, |sum, c| sum + a[(r, c)] / 3.0 * b[(c, k)])
        });
        let got = ag!((&a / 3.0) @ b);
        for (g, w) in got.iter().zip(&textbook) {
            assert_eq!(g.to_bits(), w.to_bits(), "{case}");
        }
    }
}

#[test]
fn transpose_and_matrix_product() {
    transpose_and_product::<1, 1, 1>();
    transpose_and_product::<1, 8, 1>(); // 1 × N
    transpose_and_product::<8, 1, 8>(); // N × 1
    transpose_and_product::<1, 5, 7>();
    transpose_and_product::<7, 5, 1>();
    transpose_and_product::<3, 3, 3>();
    transpose_and_product::<4, 4, 4>();
    transpose_and_product::<5, 9, 6>();
}

/// `ag!` against the method calls it stands for.
fn symbols_are_the_methods<const R: usize, const C: usize>() {
    for seed in 0..CASES {
        let mut rng = Rng(seed);
        let (x, y) = (rng.floats::<R, C>(), rng.floats::<R, C>());
        let case = format!("seed {seed} {R}x{C}");
        assert_eq!(ag!(>#x - <#x), x.max::<0>() - x.min::<0>(), "{case}");
        assert_eq!(ag!(>#.x - <#.x), x.max::<1>() - x.min::<1>(), "{case}");
        assert_eq!(ag!(>#+#:x), x.cumsum::<0>().max::<0>(), "{case}");
        assert_eq!(
            ag!(+#.(&x - &y) / 2.0),
            (&x - &y).sum::<1>() / 2.0,
            "{case}"
        );
        assert_eq!(
            ag!(-#:.x + /#:.y * 3.0),
            &x.scan_axis::<1>(Sub) + &(&y.scan_axis::<1>(Div) * 3.0),
            "{case}"
        );
        assert_eq!(ag!(~x @ y), x.transpose().matmul(&y), "{case}");
        assert_eq!(
            ag!(x @ ~y - &x @ ~x),
            x.matmul(&y.transpose()) - x.matmul(&x.transpose()),
            "{case}"
        );
    }
}

#[test]
fn symbols_match_method_calls() {
    symbols_are_the_methods::<2, 2>();
    symbols_are_the_methods::<3, 4>();
    symbols_are_the_methods::<5, 3>();
    symbols_are_the_methods::<7, 8>();
}

/// A random glyph expression. `depth` bounds the nesting.
fn glyph(rng: &mut Rng, depth: u32) -> String {
    const FUNCS: [&str; 6] = ["+", "-", "×", "÷", "⌈", "⌊"];
    const ALONG: [&str; 4] = ["/", "⌿", "\\", "⍀"];
    if depth == 0 {
        return ["a", "b", "xs", "7", "2.5", "¯3", "⍳4", "(1 2 3)"][rng.below(8) as usize].into();
    }
    let func = FUNCS[rng.below(6) as usize];
    let along = ALONG[rng.below(4) as usize];
    let inner = glyph(rng, depth - 1);
    match rng.below(9) {
        0 => format!("{inner} {func} {}", glyph(rng, depth - 1)),
        1 => format!("{func}{along} {inner}"),
        2 => format!("⍉ {inner}"),
        3 => format!("{inner} +.× {}", glyph(rng, depth - 1)),
        4 => format!("({inner})"),
        5 => format!("⍴ {inner}"),
        6 => format!("2 3⍴ {inner}"),
        7 => format!("({func}{along} ∘ ⍉) {inner}"),
        _ => format!("{func}{along} ({inner} {func} {})", glyph(rng, depth - 1)),
    }
}

#[test]
fn glyph_text_round_trips_through_the_symbols() {
    for seed in 0..5_000 {
        let mut rng = Rng(seed);
        let depth = 1 + rng.below(4) as u32;
        let source = glyph(&mut rng, depth);
        let case = format!("seed {seed}: {source}");
        let tree = Expr::parse_glyph(&source).expect(&case);
        let symbols = glyph_to_symbols(&source).expect(&case);
        let back = symbols_to_glyph(&symbols).unwrap_or_else(|e| panic!("{case}: {symbols}: {e}"));
        assert_eq!(back, tree.to_glyph(), "{case} -> {symbols}");
        // The method calls inside the notation are the canonical ones, so the
        // same text comes back from the Rust side.
        let from_rust = Expr::parse_rust(&tree.to_rust()).expect(&case);
        assert_eq!(from_rust.to_symbols(), symbols, "{case}");
    }
}

#[test]
fn glyph_text_round_trips_through_the_printer() {
    for seed in 0..2_000 {
        let mut rng = Rng(seed);
        let depth = 1 + rng.below(4) as u32;
        let source = glyph(&mut rng, depth);
        let case = format!("seed {seed}: {source}");
        let rust = glyph_to_rust(&source).unwrap_or_else(|e| panic!("{case}: {e}"));
        // Through either style of Rust and back, the meaning is unchanged …
        for style in [Style::Method, Style::Macro] {
            let printed = glyph_to_rust_with(&source, style).expect(&case);
            let back = rust_to_glyph(&printed).unwrap_or_else(|e| panic!("{case}: {printed}: {e}"));
            assert_eq!(glyph_to_rust(&back).expect(&case), rust, "{case} -> {back}");
            // … and the glyph the printer writes is a fixed point.
            let again = rust_to_glyph(&glyph_to_rust_with(&back, style).expect(&case));
            assert_eq!(again.expect(&case), back, "{case}");
        }
    }
}

//! The printer's `ag!` symbols: each case pins the printed text, reads it
//! back, compiles that same text with `ag!`, and compares the value with the
//! method calls the glyph text stands for.

use arrayglyph::prelude::*;
use arrayglyph::printer::{Expr, glyph_to_rust, glyph_to_symbols, symbols_to_glyph};

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `glyph => symbols => method calls`, all three checked against the printer
/// and the last two against each other's value.
macro_rules! check {
    ($glyph:literal => $symbols:literal, [$($sym:tt)*], $($rust:tt)*) => {{
        let printed = glyph_to_symbols($glyph).unwrap();
        assert_eq!(printed, $symbols, "symbols for {}", $glyph);
        assert_eq!(squash(&printed), squash(stringify!($($sym)*)), "compiled text");
        assert_eq!(symbols_to_glyph(&printed).unwrap(), $glyph, "reading {printed}");
        assert_eq!(
            squash(&glyph_to_rust($glyph).unwrap()),
            squash(stringify!($($rust)*)),
            "method calls for {}",
            $glyph
        );
        let expected = { $($rust)* };
        assert_eq!(ag!($($sym)*), expected, "value of {printed}");
    }};
}

#[test]
fn printed_symbols_compile_to_the_same_value() {
    let x = || Array::from_rows([[1, 5, 3], [4, 2, 6]]);
    let y = || Array::from_rows([[2, 1, 2], [3, 1, 4]]);

    let a = x();
    check!("+⌿a" => "+#a", [+#a], a.sum::<0>());
    check!("⌈⌿+⍀a" => ">#+#:a", [>#+#:a], a.cumsum::<0>().max::<0>());
    check!("⌈/a - ⌊/a" => ">#.a - <#.a", [>#.a - <#.a], a.max::<1>().zip_with(&a.min::<1>(), Sub));
    check!("-⍀a" => "-#:a", [-#:a], a.scan_axis::<0>(Sub));
    check!("÷\\a" => "/#:.a", [/#:.a], a.scan_axis::<1>(Div));
    check!("×/⍉a" => "*#.~a", [*#.~a], a.transpose().prod::<1>());
    check!("⍴a" => "a.shape()", [a.shape()], a.shape());
    check!("⍴+⌿a" => "(+#a).shape()", [(+#a).shape()], a.sum::<0>().shape());

    let (a, b) = (x(), y());
    check!("⍉a +.× b" => "~a @ b", [~a @ b], a.transpose().matmul(&b));
    check!("a +.× (⍉b +.× a)" => "a @ (~b @ a)", [a @ (~b @ a)],
        a.matmul(&b.transpose().matmul(&a)));
    check!("+/(a ⌈ b)" => "+#.a.zip_with(&b, Max)", [+#.a.zip_with(&b, Max)],
        a.zip_with(&b, Max).sum::<1>());
    check!("(+/ ∘ ⍉) a" => "train![reduce(+[1]), transpose].call(&a)",
        [train![reduce(+[1]), transpose].call(&a)],
        train![reduce(+[1]), transpose].call(&a));
    check!("a ⌈ +⍀b" => "a.zip_with(&+#:b, Max)", [a.zip_with(&+#:b, Max)],
        a.zip_with(&b.cumsum::<0>(), Max));

    check!("+/2 3⍴⍳6" => "+#.iota::<6>().reshape::<2, 3>()",
        [+#.iota::<6>().reshape::<2, 3>()], iota::<6>().reshape::<2, 3>().sum::<1>());
    check!("1 2 3 +.× ⍉¯1 0 1" => "Array::vector([1, 2, 3]) @ ~Array::vector([-1, 0, 1])",
        [Array::vector([1, 2, 3]) @ ~Array::vector([-1, 0, 1])],
        Array::vector([1, 2, 3]).matmul(&Array::vector([-1, 0, 1]).transpose()));
}

#[test]
fn repeated_variables_are_borrowed() {
    let a = Array::from_rows([[1, 5, 3], [4, 2, 6]]);
    let b = Array::from_rows([[2, 1, 2], [3, 1, 4]]);
    // `a` would be moved by the first operator and then used again.
    let expected = a.zip_with(&b, Sub).zip_with(&a, Mul).sum::<0>();
    assert_eq!(
        glyph_to_symbols("+⌿((a - b) × a)").unwrap(),
        "+#((&a - b) * &a)"
    );
    assert_eq!(ag!(+#((&a - b) * &a)), expected);

    // Reductions and `@` only borrow, so they never need the `&`.
    assert_eq!(glyph_to_symbols("a - +/a +.× a").unwrap(), "&a - +#.a @ a");
}

#[test]
fn a_reshaped_variable_can_be_used_again() {
    let a = Array::from_rows([[1, 5, 3], [4, 2, 6]]);
    check!("a +.× 3 2⍴a" => "a @ a.clone().reshape::<3, 2>()",
        [a @ a.clone().reshape::<3, 2>()], a.matmul(&a.clone().reshape::<3, 2>()));
    check!("a - 2 3⍴a" => "&a - a.clone().reshape::<2, 3>()",
        [&a - a.clone().reshape::<2, 3>()], a.zip_with(&a.clone().reshape::<2, 3>(), Sub));
    // Reading drops the clone, as it drops `&`.
    assert_eq!(symbols_to_glyph("a.clone() * 2").unwrap(), "a × 2");
}

#[test]
fn scalars_print_where_ag_accepts_them() {
    let v = || Array::vector([1, 2, 3]);
    let doubled = Array::vector([2, 4, 6]);
    assert_eq!(glyph_to_symbols("v × 2").unwrap(), "v * 2");
    assert_eq!(ag!(v() * 2), doubled);

    let w = v();
    assert_eq!(glyph_to_symbols("2 × w").unwrap(), "Array::splat(2) * w");
    assert_eq!(ag!(Array::splat(2) * w), doubled);

    let w = v();
    assert_eq!(glyph_to_symbols("w - ¯1").unwrap(), "w - -1");
    assert_eq!(ag!(w - -1), Array::vector([2, 3, 4]));

    let w = v();
    let both = "Array::splat(2) * Array::splat(3) + w";
    assert_eq!(glyph_to_symbols("2 × 3 + w").unwrap(), both);
    assert_eq!(
        ag!(Array::splat(2) * Array::splat(3) + w).as_slice(),
        &[7, 8, 9]
    );
}

#[test]
fn symbols_read_like_the_macro_does() {
    for (symbols, glyph) in [
        // The macro's own precedence: a call binds before the prefix.
        ("+#x.transpose()", "+⌿⍉x"),
        ("(+#x).transpose()", "⍉+⌿x"),
        ("x @ y * z", "x +.× y × z"),
        ("z * x @ y", "z × x +.× y"),
        ("a ->#b", "a - ⌈⌿b"),
        ("a - (b - c)", "a - (b - c)"),
        ("(a - b) - c", "a - b - c"),
        // Spaces between symbol characters, and borrows, don't matter.
        ("> # : . x", "⌈\\x"),
        ("&x - &(&y * 2)", "x - y × 2"),
        ("a.zip_with(&(b + c), Min)", "a ⌊ (b + c)"),
        // The method spelling of a symbol, and a macro call.
        ("x.sum::<0>() / 2", "+⌿x ÷ 2"),
        ("reduce!(max[1], x.transpose()) + 1", "⌈/⍉x + 1"),
        // Looser than the macro, which wants the number on the right.
        ("2 * x", "2 × x"),
    ] {
        assert_eq!(symbols_to_glyph(symbols).unwrap(), glyph, "{symbols}");
    }
}

#[test]
fn unsupported_symbols_are_errors_with_a_span() {
    for (symbols, at, message) in [
        ("a +#b", "+", "its own operator"),
        ("a >#b", ">", "expected an operator before"),
        ("a % b", "%", "no glyph form"),
        ("a + -b", "-", "unary"),
        ("%#x", "%#", "not a symbol"),
        ("#x", "#", "must follow"),
        ("@ x", "@", "left operand"),
        ("x * 1.0_f64", "1.0_", "suffixes"),
        ("{x}", "{", "unexpected character"),
        ("+#", "", "expected identifier"),
        ("(a + b", "", "expected `)`"),
        ("a b", "b", "trailing"),
        // A macro call is Rust, not notation.
        ("reduce!(+[0], +#x)", "+", "expected identifier"),
    ] {
        let err = Expr::parse_symbols(symbols).unwrap_err();
        assert_eq!(err.span.slice(symbols), at, "{symbols}: {err}");
        assert!(err.message.contains(message), "{symbols}: {err}");
    }
    // And symbols are still not accepted as Rust.
    for symbols in ["+#x", "~x", "a @ b", "a + b", "3"] {
        assert!(Expr::parse_rust(symbols).is_err(), "{symbols}");
    }
}

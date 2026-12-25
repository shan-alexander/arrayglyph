//! The symbol notation: [`ag!`](crate::ag), one macro for a whole array
//! expression.
//!
//! See [`ag!`](crate::ag) for the symbol table, the precedence rules, and
//! examples.

#[macro_export]
#[doc(hidden)]
macro_rules! __ag {
    // A token muncher with its own stack. Every rule is one step of
    // recursion, so an operand costs two steps: one to read it and one to
    // read the operator after it.
    //
    // `$k` says who wants the next operand:
    //   [@bin [sum] [product] [left-of-@] after]
    //       an expression in progress. `sum` and `product` are the Rust
    //       tokens written so far; Rust itself applies their precedence.
    //       `after` is [] at the top, or [@grp ..] inside brackets.
    //   [@pfx k [before] [after]]
    //       a prefix symbol waiting for its operand.

    // ---------- prefix symbols ----------
    (@pre $k:tt + # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumsum::<1>()]] $($t)*)
    };
    (@pre $k:tt + # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumsum::<0>()]] $($t)*)
    };
    (@pre $k:tt + # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.sum::<1>()]] $($t)*)
    };
    (@pre $k:tt + # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.sum::<0>()]] $($t)*)
    };
    (@pre $k:tt > # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummax::<1>()]] $($t)*)
    };
    (@pre $k:tt > # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummax::<0>()]] $($t)*)
    };
    (@pre $k:tt > # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.max::<1>()]] $($t)*)
    };
    (@pre $k:tt > # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.max::<0>()]] $($t)*)
    };
    (@pre $k:tt < # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummin::<1>()]] $($t)*)
    };
    (@pre $k:tt < # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cummin::<0>()]] $($t)*)
    };
    (@pre $k:tt < # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.min::<1>()]] $($t)*)
    };
    (@pre $k:tt < # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.min::<0>()]] $($t)*)
    };
    (@pre $k:tt * # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumprod::<1>()]] $($t)*)
    };
    (@pre $k:tt * # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.cumprod::<0>()]] $($t)*)
    };
    (@pre $k:tt * # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.prod::<1>()]] $($t)*)
    };
    (@pre $k:tt * # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.prod::<0>()]] $($t)*)
    };
    (@pre $k:tt - # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<1>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<0>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<1>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt - # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<0>($crate::op::Sub)]] $($t)*)
    };
    (@pre $k:tt / # : . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<1>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # : $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.scan_axis::<0>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # . $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<1>($crate::op::Div)]] $($t)*)
    };
    (@pre $k:tt / # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.reduce_axis::<0>($crate::op::Div)]] $($t)*)
    };

    // `->#x` lexes as `->` then `#`: it is a minus applied to `>#x`.
    (@pre $k:tt -> # $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [-] []] > # $($t)*)
    };
    (@pre $k:tt ~ $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [] [.transpose()]] $($t)*)
    };
    (@pre $k:tt - $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [-] []] $($t)*)
    };
    (@pre $k:tt # $($t:tt)*) => {
        $crate::__ag!(@bad "`#` must follow one of + * - / > <")
    };
    (@pre $k:tt $op:tt # $($t:tt)*) => {
        $crate::__ag!(@bad concat!("`", stringify!($op), "#` is not a symbol"))
    };
    // Rust's other unary operators, which also come before the operand.
    (@pre $k:tt & mut $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [&mut] []] $($t)*)
    };
    (@pre $k:tt & $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [&] []] $($t)*)
    };
    (@pre $k:tt ! $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [!] []] $($t)*)
    };
    (@pre $k:tt * $($t:tt)*) => {
        $crate::__ag!(@pre [@pfx $k [*] []] $($t)*)
    };

    // ---------- operands ----------
    (@pre $k:tt ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [] () [$($t)*]] $($g)*)
    };
    (@pre $k:tt [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [] [] [$($t)*]] $($g)*)
    };
    // Braces hold ordinary Rust, passed through untouched.
    (@pre $k:tt { $($g:tt)* } $($t:tt)*) => {
        $crate::__ag!(@post $k [{ $($g)* }] $($t)*)
    };
    (@pre $k:tt :: $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [:: $i] $($t)*)
    };
    (@pre $k:tt $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$i] $($t)*)
    };
    (@pre $k:tt $l:literal $($t:tt)*) => {
        $crate::__ag!(@post $k [$l] $($t)*)
    };
    (@pre $k:tt @ $($t:tt)*) => {
        $crate::__ag!(@bad "`@` needs a left operand")
    };
    (@pre $k:tt) => {
        $crate::__ag!(@bad "a value is missing")
    };
    (@pre $k:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@bad concat!("unexpected `", stringify!($x), "`"))
    };

    // ---------- postfix: binds tighter than any prefix ----------
    (@post $k:tt [$($v:tt)*] . $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* . $i] $($t)*)
    };
    // A tuple index. It must stay a plain token: a `literal` fragment
    // is not accepted after a dot.
    (@post $k:tt [$($v:tt)*] . $l:tt $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* . $l] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] :: $i:ident $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* :: $i] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] :: < $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* :: <] [] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ? $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ?] $($t)*)
    };
    // A macro call such as `vec![..]`: its contents are left alone.
    (@post $k:tt [$($v:tt)*] ! ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ! ( $($g)* )] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ! [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* ! [ $($g)* ]] $($t)*)
    };
    (@post $k:tt [$($v:tt)*] ( $($g:tt)* ) $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [$($v)*] () [$($t)*]] $($g)*)
    };
    (@post $k:tt [$($v:tt)*] [ $($g:tt)* ] $($t:tt)*) => {
        $crate::__ag!(@open [@g $k [$($v)*] [] [$($t)*]] $($g)*)
    };

    // ---------- the operand is complete ----------
    (@post [@pfx $k:tt [$($a:tt)*] [$($b:tt)*]] [$($v:tt)*] $($t:tt)*) => {
        $crate::__ag!(@post $k [$($a)* ($($v)*) $($b)*] $($t)*)
    };
    // It is the right side of `@`.
    (@post [@bin $s:tt $p:tt [$($l:tt)+] $after:tt] [$($v:tt)*] $($t:tt)*) => {
        $crate::__ag!(@post [@bin $s $p [] $after] [($($l)+).matmul(&($($v)*))] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] @ $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [] [$($p)* $($v)*] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] * $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* *] [] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] / $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* /] [] $after] $($t)*)
    };
    (@post [@bin $s:tt [$($p:tt)*] [] $after:tt] [$($v:tt)*] % $($t:tt)*) => {
        $crate::__ag!(@pre [@bin $s [$($p)* $($v)* %] [] $after] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] + $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* +] [] [] $after] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] - $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* -] [] [] $after] $($t)*)
    };
    // `a ->#b` is `a - >#b`.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] $after:tt] [$($v:tt)*] -> $($t:tt)*) => {
        $crate::__ag!(@pre [@bin [$($s)* $($p)* $($v)* -] [] [] $after] > $($t)*)
    };
    // End of the whole expression.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] []] [$($v:tt)*]) => {
        $($s)* $($p)* $($v)*
    };
    // End of one item inside brackets: the last one, or one before `,` or `;`.
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*]) => {
        $crate::__ag!(@close $g [$($done)* $($s)* $($p)* $($v)*])
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*] , $($t:tt)*) => {
        $crate::__ag!(@item $g [$($done)* $($s)* $($p)* $($v)* ,] $($t)*)
    };
    (@post [@bin [$($s:tt)*] [$($p:tt)*] [] [@grp $g:tt [$($done:tt)*]]] [$($v:tt)*] ; $($t:tt)*) => {
        $crate::__ag!(@item $g [$($done)* $($s)* $($p)* $($v)* ;] $($t)*)
    };
    (@post $k:tt $v:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@bad concat!("unexpected `", stringify!($x $($t)*), "`"))
    };

    // ---------- turbofish: copy up to the matching `>` ----------
    (@turbo $k:tt [$($v:tt)*] [] > $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [] >> $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >] > $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [<] >> $($t:tt)*) => {
        $crate::__ag!(@post $k [$($v)* >>] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [< < $($d:tt)*] >> $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* >>] [$($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [< $($d:tt)*] > $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* >] [$($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] [$($d:tt)*] < $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* <] [< $($d)*] $($t)*)
    };
    (@turbo $k:tt [$($v:tt)*] $d:tt $x:tt $($t:tt)*) => {
        $crate::__ag!(@turbo $k [$($v)* $x] $d $($t)*)
    };

    // ---------- brackets: each comma-separated item is an expression ----------
    // `$g` is [@g k [callee] bracket-kind [tokens-after]].
    (@open $g:tt) => {
        $crate::__ag!(@close $g [])
    };
    (@open $g:tt $($t:tt)+) => {
        $crate::__ag!(@pre [@bin [] [] [] [@grp $g []]] $($t)+)
    };
    // After a separator: a trailing comma ends the list.
    (@item $g:tt [$($done:tt)*]) => {
        $crate::__ag!(@close $g [$($done)*])
    };
    (@item $g:tt $done:tt $($t:tt)+) => {
        $crate::__ag!(@pre [@bin [] [] [] [@grp $g $done]] $($t)+)
    };
    (@close [@g $k:tt [$($v:tt)*] () [$($t:tt)*]] [$($in:tt)*]) => {
        $crate::__ag!(@post $k [$($v)* ($($in)*)] $($t)*)
    };
    (@close [@g $k:tt [$($v:tt)*] [] [$($t:tt)*]] [$($in:tt)*]) => {
        $crate::__ag!(@post $k [$($v)* [$($in)*]] $($t)*)
    };

    // ---------- errors ----------
    (@bad $m:expr) => {
        ::core::compile_error!(::core::concat!("ag!: ", $m, ". ", $crate::__ag!(@help)))
    };
    (@help) => {
        "Symbols: +# *# -# /# ># <# reduce down columns, '#.' along rows, '#:' and '#:.' are running results, ~ transposes, @ is the matrix product. Also Rust's + - * / %, unary - ! & *, calls, fields, indexing and ?. Put any other Rust inside { }"
    };
}

/// Writes a whole array expression in short ASCII symbols.
///
/// `ag!(…)` takes one expression and expands it, at compile time, into the
/// typed method calls you could write by hand. Nothing is parsed at run
/// time, and the expansion does no allocation or copy beyond what those
/// methods do. Shapes stay in the type, so a shape mismatch is still a
/// compile error.
///
/// The name is short, like the notation, and is the crate's initials.
///
/// # Symbols
///
/// `#` marks a reduction, and the character before it names the function.
/// With no suffix it runs **down the columns** (axis 0, `R × C → 1 × C`).
/// `#.` runs **along the rows** (axis 1, `R × C → R × 1`). `#:` is a running
/// result (a scan) down the columns, and `#:.` along the rows. A scan keeps
/// the shape.
///
/// | function | down columns | along rows | running, down | running, along |
/// |---|---|---|---|---|
/// | sum | `+#x` | `+#.x` | `+#:x` | `+#:.x` |
/// | product | `*#x` | `*#.x` | `*#:x` | `*#:.x` |
/// | maximum | `>#x` | `>#.x` | `>#:x` | `>#:.x` |
/// | minimum | `<#x` | `<#.x` | `<#:x` | `<#:.x` |
/// | subtract | `-#x` | `-#.x` | `-#:x` | `-#:.x` |
/// | divide | `/#x` | `/#.x` | `/#:x` | `/#:.x` |
///
/// Each one is the method you would call: `x.sum::<0>()`, `x.prod::<1>()`,
/// `x.cummax::<0>()` and so on. There is no named method for subtract and
/// divide, so `-#x` is `x.reduce_axis::<0>(Sub)` and `/#:.x` is
/// `x.scan_axis::<1>(Div)`.
///
/// Every reduction is a **left fold**, the same as [`reduce!`](crate::reduce):
/// `-#.` of `a b c` is `(a - b) - c`, and `/#.` is `(a / b) / c`. APL folds
/// from the right; this crate does not. A scan keeps every step of the same
/// fold: `-#:.` of `a b c` is `a`, `a - b`, `(a - b) - c`.
///
/// | symbol | meaning | expands to |
/// |---|---|---|
/// | `~x` | transpose | `x.transpose()` |
/// | `x @ y` | matrix product | `x.matmul(&y)` |
/// | `+ - * / %` | elementwise, or with a scalar on the right | unchanged Rust |
///
/// # Precedence
///
/// From tightest to loosest:
///
/// 1. calls, fields, indexing and `?`: `x.f()`, `x[i]`;
/// 2. prefixes: the reductions, `~`, and Rust's unary `-`, `!`, `&`, `*`;
/// 3. `*`, `/`, `%` and `@`, left to right;
/// 4. `+` and `-`, left to right.
///
/// So a prefix applies to the whole call after it, as Rust's unary minus
/// does: `+#x.f()` is `x.f().sum::<0>()`, and to call `f` on the sum write
/// `(+#x).f()`. In particular the scalar from a `1 × 1` result is
/// `(+#.v).item()`. `x @ y * z` is `(x @ y) * z`, and `z * x @ y` is
/// `(z * x) @ y`.
///
/// A symbol after an operand needs its own operator: `a - +#b`, not
/// `a +#b`, which is an error.
///
/// Spaces between symbol characters don't matter (`> # x` is `>#x`). Edition
/// 2024 reserves `##` and an identifier glued to `#`, such as `x#`, so
/// neither is part of the notation.
///
/// # What else may appear
///
/// Literals, paths, fields, method and function calls (with turbofish),
/// indexing, array literals, parentheses, macro calls such as `vec![..]`, and
/// the operators above. Items inside brackets are read as notation too, except
/// inside a macro call, whose contents are passed through. Anything else (comparisons, `as`, closures, ranges, blocks) goes inside
/// `{ }`, which is passed to Rust untouched: `ag!(x.map({|v| v * v}))`.
///
/// # Ownership
///
/// The expansion is ordinary Rust, so ownership works as usual. Reductions,
/// `~` and `@` only borrow. `+ - * / %` and unary `-` **take** their array
/// operands. Put `&` on the ones you want to keep: `&x - &y`. Owned and
/// borrowed arrays mix, so `&x - &y - &z` works.
///
/// # Axes and shapes
///
/// A vector is `1 × N`, so its axis 0 has length 1, and reducing or
/// scanning a length-1 axis is a compile error. Use the row forms for a
/// vector: `+#.v`, `+#:.v`.
///
/// `>#.x - <#.x` works because both sides reduce along the rows and both
/// are `R × 1`. `>#x - <#.x` is `1 × C` minus `R × 1`, a compile error unless
/// both are `1 × 1`.
///
/// # Very long expressions
///
/// The macro reads one or two tokens per step, and Rust stops a macro after
/// 128 steps by default. In one flat chain such as `a + b + …` that is room
/// for about 60 plain operands, 30 with a prefix (`&a`, `+#a`), 40 matrices
/// joined by `@`, 14 written as method calls (`a.sum::<0>()`), or 10
/// bracketed pairs (`(&a * &b)`). Past that the compiler says "recursion
/// limit reached": split the expression with a `let`, or add
/// `#![recursion_limit = "256"]` to your crate.
///
/// # Examples
///
/// Give float literals a type (`1.0_f64`) when an array meets a scalar:
/// both `f32` and `f64` would fit otherwise.
///
/// ```
/// use arrayglyph::{ag, Array};
///
/// let x = Array::from_rows([[1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]]);
/// assert_eq!(ag!(+#x / 2.0).as_slice(), &[2.5, 3.5, 4.5]); // column means
///
/// // Row max minus row min: both sides are 2 × 1.
/// assert_eq!(ag!(>#.x - <#.x).as_slice(), &[2.0, 2.0]);
///
/// // Largest running total of each column.
/// assert_eq!(ag!(>#+#:x).as_slice(), &[5.0, 7.0, 9.0]);
///
/// // Transpose and matrix product.
/// let y = Array::from_rows([[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
/// assert_eq!(ag!(x @ y).as_slice(), &[4.0, 5.0, 10.0, 11.0]);
/// assert_eq!(ag!(~y @ ~x), ag!(~(x @ y)));
///
/// // `&` keeps an operand for later.
/// assert_eq!(ag!(+#.(&x * &x)).as_slice(), &[14.0, 77.0]);
/// assert_eq!(x.shape(), (2, 3));
/// ```
///
/// A shape mismatch is a compile error:
///
/// ```compile_fail,E0308
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
/// let _ = ag!(>#x - <#.x); // 1 × 3 minus 2 × 1
/// ```
///
/// So is a matrix product whose inner sizes differ:
///
/// ```compile_fail,E0308
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
/// let _ = ag!(x @ x); // 2 × 3 times 2 × 3
/// ```
///
/// An unsupported symbol is a compile error that lists what is supported:
///
/// ```text
/// error: ag!: `%#` is not a symbol. Symbols: +# *# -# /# ># <# reduce down
///        columns, '#.' along rows, …
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(%#x); // no remainder reduction
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(^#x); // not a symbol
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(#x); // `#` needs a function
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(x +#x); // write `x + +#x`
/// ```
///
/// ```compile_fail
/// use arrayglyph::{ag, Array};
/// let x = Array::from_rows([[1, 2], [3, 4]]);
/// let _ = ag!(x == x); // comparisons go in `{ }`
/// ```
#[macro_export]
macro_rules! ag {
    ($($t:tt)*) => {
        $crate::__ag!(@pre [@bin [] [] [] []] $($t)*)
    };
}

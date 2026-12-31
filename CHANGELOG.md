# Changelog

## Unreleased

* Scalar operators on borrowed arrays (`&a + s`, `&a - s`, `&a * s`, `&a / s`,
  `&a % s`) now compute the result in a single pass instead of cloning the
  array first, matching `-&a`. Measured on `&x * 2.0`: 4×4 20.5 → 13.1 ns,
  100×10 322.5 → 134.7 ns, 1000×100 47.2 → 20.6 µs, 100000×20 1.88 → 1.13 ms.
* `Array::broadcast` copies whole rows, fills rows from a column, and clones
  whole arrays. Results of 16 elements or fewer keep the earlier
  element-by-element loop, and so do results of up to 32 elements made by
  repeating a row of fewer than 8 elements.
* `Array::scan` and `Array::scan_axis` copy the array and then fold it in
  place, down the columns or along each row. A scan of a plain array used to
  build the result one pushed element at a time. The fold order is unchanged.
  Arrays of 100 elements or fewer keep the earlier loop, and so do scans
  along axis 1 of a few wide arrays just over 100 elements.
* `Array::reduce` and `reduce_axis::<0>` (`f⌿ x`, down the columns) take two
  rows per pass, like `ag!` already did. `x.max::<0>()` took about 40% of the
  time at 100×10, about 70% at 1000×100 and about 75% at 100000×20. Each
  column still folds from the top down, so `-` and `÷` give the same results.
* The pretty-printer reads and writes the `ag!` symbols:
  `Expr::parse_symbols`, `Expr::to_symbols`, `glyph_to_symbols`,
  `symbols_to_glyph`, and `arrayglyph-fmt --to-symbols` and
  `--from <glyph|rust|symbols>`.
* The pretty-printer clones a variable that is reshaped and used again, so
  the text compiles: `m +.× 3 2⍴m` prints
  `m.matmul(&m.clone().reshape::<3, 2>())`. It used to print a use of a moved
  value. Reading Rust or `ag!` text accepts `.clone()` and drops it.
* `ag!((x - y) * x + y)`: a short elementwise expression that is the whole
  `ag!` call now runs as one loop with at most one new array, not one loop
  per operator.
* `ag!`: a reduction down the columns of a bracket, as in
  `+#((x - y) * x + y)`, takes two rows per pass and finds them without a
  bounds check each. It took half the time at 100×10 and about 30% less at
  1000×100. Results are the same to the bit.
* `ag!`: a short elementwise bracket inside a longer expression, as in
  `~((x - y) * x)` or `((x - y) * x + y) @ z`, is filled by one loop too.
* `ag!`: a bracket now counts as one operand towards Rust's macro recursion
  limit. An expression can hold about 50 bracketed pairs such as `(&a * &b)`,
  up from 10, before it needs a higher `recursion_limit`.
* `ag!` accepts two unary minuses in a row next to another operand under a
  reduction, as in `+#(&b * -(-&a))`. It used to be a type error.
* `Array::transpose` (`~x`) moves the elements in 32×32 blocks, so that the
  reads stay in cache. It took about 40% of the time at 1000×100 and
  2000×2000, and about a quarter at 100000×20. Arrays of 64 elements or
  fewer keep the old loop. The result is the same.

## 0.1.0

The first release. Needs Rust 1.85 or later.

* `Array<T, ROWS, COLS>`: an array whose shape is part of its type, with
  elementwise operators, a scalar on the right, matrix product, transpose,
  reshape, and `iota`. Views with a stride.
* Reductions and scans along either axis, as left folds.
* `ag!`: array expressions in short ASCII symbols (`+#x`, `>#.x`, `~x`,
  `x @ y`). A short bracketed expression under a reduction or scan runs as
  one loop.
* The `reduce!`, `scan!`, `train!` and `prof!` macros.
* A pretty-printer between APL-style glyphs and Rust, as a library and as the
  `arrayglyph-fmt` command.
* `table::Table`, a small loader for labelled CSV.

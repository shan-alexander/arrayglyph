# Changelog

## Unreleased

* `ag!((x - y) * x + y)`: a short elementwise expression that is the whole
  `ag!` call now runs as one loop with at most one new array, not one loop
  per operator.
* `ag!`: a reduction down the columns of a bracket, as in
  `+#((x - y) * x + y)`, takes two rows per pass and finds them without a
  bounds check each. It took half the time at 100×10 and about 30% less at
  1000×100. Results are the same to the bit.
* `ag!` accepts two unary minuses in a row next to another operand under a
  reduction, as in `+#(&b * -(-&a))`. It used to be a type error.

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

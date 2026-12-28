# Changelog

## Unreleased

* `Array::scan` and `Array::scan_axis` copy the array and then fold it in
  place, down the columns or along each row. A scan of a plain array used to
  build the result one pushed element at a time. The fold order is unchanged.
  Arrays of 100 elements or fewer keep the earlier loop, and so do scans
  along axis 1 of a few wide arrays just over 100 elements.
* The pretty-printer reads and writes the `ag!` symbols:
  `Expr::parse_symbols`, `Expr::to_symbols`, `glyph_to_symbols`,
  `symbols_to_glyph`, and `arrayglyph-fmt --to-symbols` and
  `--from <glyph|rust|symbols>`.
* The pretty-printer clones a variable that is reshaped and used again, so
  the text compiles: `m +.× 3 2⍴m` prints
  `m.matmul(&m.clone().reshape::<3, 2>())`. It used to print a use of a moved
  value. Reading Rust or `ag!` text accepts `.clone()` and drops it.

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

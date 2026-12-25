# Changelog

## Unreleased

* The pretty-printer reads and writes the `ag!` symbols:
  `Expr::parse_symbols`, `Expr::to_symbols`, `glyph_to_symbols`,
  `symbols_to_glyph`, and `arrayglyph-fmt --to-symbols` and
  `--from <glyph|rust|symbols>`.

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

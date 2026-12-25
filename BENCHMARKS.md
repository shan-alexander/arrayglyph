# Benchmarks

This version against commit 27fdea6, on the same work. One command runs both
tables:

```sh
cargo bench --bench versions --bench matmul
```

Each figure is the fastest of 15 to 60 samples, the versions taking turns. No
benchmark crate is used.

Measured 2026-12-25, 02:04 EST, with rustc 1.100.1, release profile, on an
8-thread Intel Xeon virtual machine that was also running other builds (load
average 4.6 to 5.5). Expect other numbers on other machines, a few
nanoseconds of movement in the smallest rows, and about 10% in the largest.

## Reductions, scans and elementwise expressions

`x` and `y` are `f64` arrays. "27fdea6" is the work written with methods, one
array per operator, which is all that version had. It runs in
`benches/versions.rs` on methods that have not changed since; its figures and
its results, bit for bit, were checked once against a build of 27fdea6 itself.
"Now" is `ag!` on the same expression. Above 1× is faster.

| work | size | 27fdea6 | now | hand loop | 27fdea6 ÷ now |
|---|---|---|---|---|---|
| `+#((x - y) * x + y)` | 4×4 | 50.5 ns | 39.9 ns | 21.7 ns | 1.26× |
| `+#.((x - y) * x + y)` | 4×4 | 49.6 ns | 23.5 ns | 23.4 ns | 2.11× |
| `+#:((x - y) * x + y)` | 4×4 | 52.6 ns | 33.1 ns | 22.1 ns | 1.59× |
| `(x - y) * x + y` | 4×4 | 40.9 ns | 27.6 ns | 13.1 ns | 1.49× |
| `>#x - <#x` | 4×4 | 33.7 ns | 32.3 ns | 44.5 ns | 1.04× |
| `+#((x - y) * x + y)` | 100×10 | 1.21 µs | 1.11 µs | 334.2 ns | 1.09× |
| `+#.((x - y) * x + y)` | 100×10 | 716.2 ns | 462.5 ns | 537.2 ns | 1.55× |
| `+#:((x - y) * x + y)` | 100×10 | 1.34 µs | 1.05 µs | 493.1 ns | 1.28× |
| `(x - y) * x + y` | 100×10 | 563.0 ns | 520.9 ns | 240.1 ns | 1.08× |
| `>#x - <#x` | 100×10 | 1.12 µs | 1.15 µs | 594.0 ns | 0.98× |
| `+#((x - y) * x + y)` | 1000×100 | 712.59 µs | 53.04 µs | 33.83 µs | 13.43× |
| `+#.((x - y) * x + y)` | 1000×100 | 722.29 µs | 62.84 µs | 55.36 µs | 11.49× |
| `+#:((x - y) * x + y)` | 1000×100 | 661.45 µs | 75.25 µs | 66.44 µs | 8.79× |
| `(x - y) * x + y` | 1000×100 | 676.93 µs | 123.36 µs | 53.00 µs | 5.49× |
| `>#x - <#x` | 1000×100 | 45.86 µs | 39.75 µs | 50.87 µs | 1.15× |
| `+#((x - y) * x + y)` | 100000×20 | 18.20 ms | 1.60 ms | 1.12 ms | 11.35× |
| `+#.((x - y) * x + y)` | 100000×20 | 17.58 ms | 1.26 ms | 1.26 ms | 13.91× |
| `+#:((x - y) * x + y)` | 100000×20 | 15.18 ms | 2.39 ms | 2.37 ms | 6.35× |
| `(x - y) * x + y` | 100000×20 | 14.18 ms | 7.37 ms | 1.63 ms | 1.92× |
| `>#x - <#x` | 100000×20 | 1.50 ms | 1.50 ms | 1.62 ms | 1.00× |

* A reduction or scan of a bracket now runs as [one loop](DESIGN.md), so at
  1000×100 and above it is 6 to 14 times faster and at or near the hand-written
  loop for rows and scans, and within about 1.6 times down columns.
* **Small arrays gain little.** At 100×10 the column sum is barely faster than
  before (1.1×) and about three times the hand loop.
* **`>#x - <#x` did not change.** It is two reductions of a plain name, with
  nothing to fuse.
* **`(x - y) * x + y` alone is not fused.** It is faster because an operator
  now reuses the storage of an owned left operand, and is still 2 to 4.5 times
  the hand loop on large arrays.

## Matrix product

`matmul` used to compute one dot product per element of the result, which
walks down a column of the right-hand matrix. It now walks rows of both
inputs, except where the old order is as good or better: a one-column result,
and matrices up to 3 × 3. Both orders add each element's terms in the same
order, so results are identical (`tests/matmul.rs` keeps the old kernel as
the reference).

"Before" is the kernel of 27fdea6, kept in `benches/matmul.rs`; "after" is
`Array::matmul`.

| shape | sizes | type | before | after | before ÷ after |
|---|---|---|---|---|---|
| tiny | 1×1 · 1×1 | f64 | 8.8 ns | 9.7 ns | 0.90× |
| tiny | 1×1 · 1×1 | i64 | 9.4 ns | 9.3 ns | 1.01× |
| tiny | 2×2 · 2×2 | f64 | 19.5 ns | 19.6 ns | 0.99× |
| tiny | 2×2 · 2×2 | i64 | 18.8 ns | 18.9 ns | 0.99× |
| tiny | 3×3 · 3×3 | f64 | 22.4 ns | 27.1 ns | 0.83× |
| tiny | 3×3 · 3×3 | i64 | 22.5 ns | 22.3 ns | 1.01× |
| tiny | 4×4 · 4×4 | f64 | 49.9 ns | 37.6 ns | 1.33× |
| tiny | 4×4 · 4×4 | i64 | 35.0 ns | 39.7 ns | 0.88× |
| tiny | 5×5 · 5×5 | f64 | 90.3 ns | 50.9 ns | 1.77× |
| tiny | 5×5 · 5×5 | i64 | 64.8 ns | 56.9 ns | 1.14× |
| small | 8×8 · 8×8 | f64 | 420.2 ns | 151.9 ns | 2.77× |
| small | 8×8 · 8×8 | i64 | 359.1 ns | 181.3 ns | 1.98× |
| small | 16×16 · 16×16 | f64 | 3.09 µs | 1.45 µs | 2.12× |
| small | 16×16 · 16×16 | i64 | 2.91 µs | 1.59 µs | 1.83× |
| medium | 64×64 · 64×64 | f64 | 539.97 µs | 43.81 µs | 12.33× |
| medium | 64×64 · 64×64 | i64 | 124.81 µs | 119.90 µs | 1.04× |
| large | 200×200 · 200×200 | f64 | 18.94 ms | 1.62 ms | 11.71× |
| large | 200×200 · 200×200 | i64 | 3.86 ms | 3.63 ms | 1.06× |
| large | 512×512 · 512×512 | f64 | 358.27 ms | 32.20 ms | 11.13× |
| large | 512×512 · 512×512 | i64 | 249.67 ms | 62.48 ms | 4.00× |
| dot product | 1×200 · 200×1 | f64 | 94.7 ns | 95.8 ns | 0.99× |
| dot product | 1×200 · 200×1 | i64 | 105.8 ns | 105.9 ns | 1.00× |
| matrix × column | 200×200 · 200×1 | f64 | 17.88 µs | 17.92 µs | 1.00× |
| matrix × column | 200×200 · 200×1 | i64 | 20.38 µs | 20.41 µs | 1.00× |
| row × matrix | 1×200 · 200×200 | f64 | 93.61 µs | 7.79 µs | 12.02× |
| row × matrix | 1×200 · 200×200 | i64 | 19.56 µs | 18.14 µs | 1.08× |
| outer product | 200×1 · 1×200 | f64 | 34.60 µs | 13.75 µs | 2.52× |
| outer product | 200×1 · 1×200 | i64 | 34.95 µs | 24.24 µs | 1.44× |
| narrow result | 200×200 · 200×3 | f64 | 283.07 µs | 35.48 µs | 7.98× |
| narrow result | 200×200 · 200×3 | i64 | 56.53 µs | 37.98 µs | 1.49× |
| short result | 3×200 · 200×200 | f64 | 292.15 µs | 25.06 µs | 11.66× |
| short result | 3×200 · 200×200 | i64 | 59.84 µs | 54.38 µs | 1.10× |

What got slower:

* **1 × 1 `f64`** measured 9.7 ns against 8.8 ns. The code for this size is
  the old order in both, and other runs had the two level.
* **4 × 4 `i64`** takes about 5 ns longer (35 → 40 ns). 4 × 4 `f64` gains more
  than that, so 4 × 4 uses the row order.
* **3 × 3 `f64`** uses the old order and still measured 27 ns against 22 ns
  here; other runs gave 23 ns. The arithmetic is the same, so this comes from
  how the compiled code happens to be laid out.

The large `f64` gain is mostly vector instructions over contiguous rows. The
`i64` gain is smaller, and shows mainly once a matrix no longer fits in cache.

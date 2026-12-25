# Benchmarks

This version against commit 27fdea6, on the same work. One command runs both
tables:

```sh
cargo bench --bench versions --bench matmul
```

Each figure is the fastest of 15 to 60 samples, the versions taking turns. No
benchmark crate is used.

Measured 2026-12-25, the matrix products at 02:04 EST and the rest at 10:31
EST, with rustc 1.100.1, release profile, on an
8-thread Intel Xeon virtual machine that was also running other builds (load
average 2 to 5.5). Expect other numbers on other machines, a few
nanoseconds of movement in the smallest rows, and about 10% in the largest.

## Reductions, scans and elementwise expressions

`x` and `y` are `f64` arrays. "27fdea6" is the work written with methods, one
array per operator, which is all that version had. It runs in
`benches/versions.rs` on methods that have not changed since; its figures and
its results, bit for bit, were checked once against a build of 27fdea6 itself.
"Now" is `ag!` on the same expression. Above 1× is faster.

| work | size | 27fdea6 | now | hand loop | 27fdea6 ÷ now |
|---|---|---|---|---|---|
| `+#((x - y) * x + y)` | 4×4 | 53.3 ns | 39.5 ns | 22.8 ns | 1.35× |
| `+#.((x - y) * x + y)` | 4×4 | 51.2 ns | 23.8 ns | 23.4 ns | 2.15× |
| `+#:((x - y) * x + y)` | 4×4 | 54.2 ns | 26.5 ns | 21.9 ns | 2.05× |
| `(x - y) * x + y` | 4×4 | 38.5 ns | 22.7 ns | 13.1 ns | 1.70× |
| `>#x - <#x` | 4×4 | 33.0 ns | 32.6 ns | 44.4 ns | 1.01× |
| `+#((x - y) * x + y)` | 100×10 | 1.20 µs | 1.11 µs | 334.3 ns | 1.08× |
| `+#.((x - y) * x + y)` | 100×10 | 715.2 ns | 476.3 ns | 537.7 ns | 1.50× |
| `+#:((x - y) * x + y)` | 100×10 | 1.35 µs | 614.8 ns | 492.1 ns | 2.19× |
| `(x - y) * x + y` | 100×10 | 569.7 ns | 277.5 ns | 246.0 ns | 2.05× |
| `>#x - <#x` | 100×10 | 1.36 µs | 1.24 µs | 593.5 ns | 1.09× |
| `+#((x - y) * x + y)` | 1000×100 | 688.35 µs | 54.97 µs | 34.61 µs | 12.52× |
| `+#.((x - y) * x + y)` | 1000×100 | 679.91 µs | 62.15 µs | 54.13 µs | 10.94× |
| `+#:((x - y) * x + y)` | 1000×100 | 634.32 µs | 74.23 µs | 65.32 µs | 8.55× |
| `(x - y) * x + y` | 1000×100 | 641.11 µs | 70.00 µs | 53.12 µs | 9.16× |
| `>#x - <#x` | 1000×100 | 45.88 µs | 39.75 µs | 51.06 µs | 1.15× |
| `+#((x - y) * x + y)` | 100000×20 | 15.74 ms | 1.51 ms | 1.00 ms | 10.45× |
| `+#.((x - y) * x + y)` | 100000×20 | 15.29 ms | 1.12 ms | 1.14 ms | 13.69× |
| `+#:((x - y) * x + y)` | 100000×20 | 13.55 ms | 2.26 ms | 2.25 ms | 6.00× |
| `(x - y) * x + y` | 100000×20 | 12.20 ms | 4.71 ms | 1.63 ms | 2.59× |
| `>#x - <#x` | 100000×20 | 1.46 ms | 1.46 ms | 1.65 ms | 1.00× |

* A reduction or scan of a bracket now runs as [one loop](DESIGN.md), so at
  1000×100 and above it is 6 to 14 times faster and at or near the hand-written
  loop for rows and scans, and within about 1.6 times down columns.
* **Small arrays gain little.** At 100×10 the column sum is barely faster than
  before (1.1×) and about three times the hand loop.
* **`>#x - <#x` did not change.** It is two reductions of a plain name, with
  nothing to fuse.
* **`(x - y) * x + y` alone is one loop too.** The 100000×20 row understates
  it: with three versions taking turns on 16 MB results, most of that time is
  the operating system handing out memory. The next table runs each way on its
  own.

"Operators" is the same expression without `ag!`. An operand without `&` is
owned, and both ways write the result over it.

| whole expression | size | operators | ag! | operators ÷ ag! |
|---|---|---|---|---|
| `(&x - &y) * &x + &y` | 4×4 | 30.6 ns | 22.8 ns | 1.34× |
| `(x - &y) * &y + &y` | 4×4 | 36.0 ns | 42.8 ns | 0.84× |
| `x * 2.0 + 1.0` | 4×4 | 27.0 ns | 28.1 ns | 0.96× |
| `(&x - &y) * &x + &y` | 100×10 | 542.1 ns | 276.8 ns | 1.96× |
| `(x - &y) * &y + &y` | 100×10 | 619.6 ns | 412.6 ns | 1.50× |
| `x * 2.0 + 1.0` | 100×10 | 389.5 ns | 288.7 ns | 1.35× |
| `(&x - &y) * &x + &y` | 1000×100 | 170.73 µs | 53.67 µs | 3.18× |
| `(x - &y) * &y + &y` | 1000×100 | 88.33 µs | 46.81 µs | 1.89× |
| `x * 2.0 + 1.0` | 1000×100 | 44.55 µs | 27.58 µs | 1.62× |
| `(&x - &y) * &x + &y` | 100000×20 | 10.95 ms | 1.66 ms | 6.61× |
| `(x - &y) * &y + &y` | 100000×20 | 3.40 ms | 1.10 ms | 3.08× |
| `x * 2.0 + 1.0` | 100000×20 | 1.15 ms | 615.14 µs | 1.87× |

* **At 4×4 an owned operand gains nothing** and can lose a few nanoseconds:
  the operators already made no array, and there is little arithmetic to save.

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

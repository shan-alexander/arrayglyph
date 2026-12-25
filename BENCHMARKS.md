# Benchmarks

## Matrix product

`matmul` used to compute one dot product per element of the result, which
walks down a column of the right-hand matrix. It now walks rows of both
inputs, except where the old order is as good or better: a one-column result,
and matrices up to 3 × 3. Both orders add each element's terms in the same
order, so results are identical (`tests/matmul.rs` keeps the old kernel as
the reference).

```sh
cargo bench --bench matmul
```

"Before" is the old kernel, kept in `benches/matmul.rs`; "after" is
`Array::matmul`. Above 1× is faster. Each figure is the fastest of 15 to 60
samples, the two kernels taking turns.

Measured 2026-12-25 with rustc 1.100.1, release profile, on an 8-thread Intel
Xeon virtual machine that was running other builds (load average 6.3 at the
start and 8.3 at the end). Expect other numbers on other machines, and a few
nanoseconds of run-to-run movement in the smallest rows.

| shape | sizes | type | before | after | before ÷ after |
|---|---|---|---|---|---|
| tiny | 1×1 · 1×1 | f64 | 9.4 ns | 9.7 ns | 0.97× |
| tiny | 1×1 · 1×1 | i64 | 9.4 ns | 9.0 ns | 1.04× |
| tiny | 2×2 · 2×2 | f64 | 19.4 ns | 19.6 ns | 0.99× |
| tiny | 2×2 · 2×2 | i64 | 18.8 ns | 19.2 ns | 0.98× |
| tiny | 3×3 · 3×3 | f64 | 22.4 ns | 27.3 ns | 0.82× |
| tiny | 3×3 · 3×3 | i64 | 22.4 ns | 22.4 ns | 1.00× |
| tiny | 4×4 · 4×4 | f64 | 49.7 ns | 37.6 ns | 1.32× |
| tiny | 4×4 · 4×4 | i64 | 34.7 ns | 39.7 ns | 0.88× |
| tiny | 5×5 · 5×5 | f64 | 90.1 ns | 50.9 ns | 1.77× |
| tiny | 5×5 · 5×5 | i64 | 64.5 ns | 56.8 ns | 1.14× |
| small | 8×8 · 8×8 | f64 | 417.7 ns | 153.2 ns | 2.73× |
| small | 8×8 · 8×8 | i64 | 358.8 ns | 181.5 ns | 1.98× |
| small | 16×16 · 16×16 | f64 | 3.09 µs | 1.45 µs | 2.12× |
| small | 16×16 · 16×16 | i64 | 2.92 µs | 1.67 µs | 1.75× |
| medium | 64×64 · 64×64 | f64 | 533.94 µs | 39.93 µs | 13.37× |
| medium | 64×64 · 64×64 | i64 | 124.89 µs | 119.89 µs | 1.04× |
| large | 200×200 · 200×200 | f64 | 18.95 ms | 1.62 ms | 11.72× |
| large | 200×200 · 200×200 | i64 | 3.86 ms | 3.62 ms | 1.07× |
| large | 512×512 · 512×512 | f64 | 369.87 ms | 31.09 ms | 11.89× |
| large | 512×512 · 512×512 | i64 | 244.95 ms | 62.97 ms | 3.89× |
| dot product | 1×200 · 200×1 | f64 | 93.6 ns | 95.1 ns | 0.98× |
| dot product | 1×200 · 200×1 | i64 | 105.8 ns | 105.9 ns | 1.00× |
| matrix × column | 200×200 · 200×1 | f64 | 17.81 µs | 17.82 µs | 1.00× |
| matrix × column | 200×200 · 200×1 | i64 | 20.40 µs | 20.41 µs | 1.00× |
| row × matrix | 1×200 · 200×200 | f64 | 93.62 µs | 7.51 µs | 12.47× |
| row × matrix | 1×200 · 200×200 | i64 | 19.56 µs | 18.14 µs | 1.08× |
| outer product | 200×1 · 1×200 | f64 | 34.59 µs | 13.80 µs | 2.51× |
| outer product | 200×1 · 1×200 | i64 | 35.06 µs | 24.24 µs | 1.45× |
| narrow result | 200×200 · 200×3 | f64 | 283.14 µs | 35.38 µs | 8.00× |
| narrow result | 200×200 · 200×3 | i64 | 56.49 µs | 38.12 µs | 1.48× |
| short result | 3×200 · 200×200 | f64 | 294.71 µs | 23.77 µs | 12.40× |
| short result | 3×200 · 200×200 | i64 | 59.77 µs | 54.37 µs | 1.10× |

What got slower:

* **4 × 4 `i64`** takes about 5 ns longer (35 → 40 ns). 4 × 4 `f64` gains more
  than that, so 4 × 4 uses the row order.
* **3 × 3 `f64`** uses the old order and still measured 27 ns against 22 ns
  here; other runs gave 23 ns. The arithmetic is the same, so this comes from
  how the compiled code happens to be laid out.

The large `f64` gain is mostly vector instructions over contiguous rows. The
`i64` gain is smaller, and shows mainly once a matrix no longer fits in cache.

# Benchmarks

This version against commit 27fdea6, on the same work. One command runs both
tables:

```sh
cargo bench --bench versions --bench matmul
```

Each figure is the fastest of 15 to 60 samples, the versions taking turns. No
benchmark crate is used.

Measured with rustc 1.100.1, release profile, on an 8-thread Intel Xeon
virtual machine that was also running other work: the matrix products on
2026-12-25 at 02:04 EST, the rest on 2026-12-26 at 03:31 EST (load average 2
to 5.5). Expect other numbers on other machines, a few
nanoseconds of movement in the smallest rows, and about 10% in the largest.

## Reductions, scans and elementwise expressions

`x` and `y` are `f64` arrays. "27fdea6" is the work written with methods, one
array per operator, which is all that version had. It runs in
`benches/versions.rs` on methods that have not changed since; its figures and
its results, bit for bit, were checked once against a build of 27fdea6 itself.
"Now" is `ag!` on the same expression. Above 1× is faster.

| work | size | 27fdea6 | now | hand loop | 27fdea6 ÷ now |
|---|---|---|---|---|---|
| `+#((x - y) * x + y)` | 4×4 | 49.8 ns | 22.9 ns | 21.7 ns | 2.18× |
| `+#.((x - y) * x + y)` | 4×4 | 51.3 ns | 23.8 ns | 23.4 ns | 2.16× |
| `+#:((x - y) * x + y)` | 4×4 | 51.6 ns | 26.5 ns | 21.9 ns | 1.95× |
| `(x - y) * x + y` | 4×4 | 41.1 ns | 22.7 ns | 13.4 ns | 1.81× |
| `>#x - <#x` | 4×4 | 33.8 ns | 33.5 ns | 44.0 ns | 1.01× |
| `+#((x - y) * x + y)` | 100×10 | 1.24 µs | 546.9 ns | 344.8 ns | 2.27× |
| `+#.((x - y) * x + y)` | 100×10 | 726.5 ns | 473.5 ns | 537.2 ns | 1.53× |
| `+#:((x - y) * x + y)` | 100×10 | 1.35 µs | 614.1 ns | 492.2 ns | 2.20× |
| `(x - y) * x + y` | 100×10 | 560.8 ns | 278.1 ns | 238.9 ns | 2.02× |
| `>#x - <#x` | 100×10 | 1.14 µs | 1.16 µs | 593.2 ns | 0.98× |
| `+#((x - y) * x + y)` | 1000×100 | 737.57 µs | 37.77 µs | 32.70 µs | 19.53× |
| `+#.((x - y) * x + y)` | 1000×100 | 725.73 µs | 62.14 µs | 53.64 µs | 11.68× |
| `+#:((x - y) * x + y)` | 1000×100 | 668.59 µs | 72.70 µs | 63.46 µs | 9.20× |
| `(x - y) * x + y` | 1000×100 | 687.86 µs | 70.08 µs | 50.71 µs | 9.82× |
| `>#x - <#x` | 1000×100 | 45.88 µs | 39.75 µs | 50.72 µs | 1.15× |
| `+#((x - y) * x + y)` | 100000×20 | 20.47 ms | 1.27 ms | 1.13 ms | 16.08× |
| `+#.((x - y) * x + y)` | 100000×20 | 17.09 ms | 1.18 ms | 1.20 ms | 14.45× |
| `+#:((x - y) * x + y)` | 100000×20 | 16.70 ms | 2.36 ms | 2.34 ms | 7.07× |
| `(x - y) * x + y` | 100000×20 | 15.13 ms | 5.75 ms | 1.70 ms | 2.63× |
| `>#x - <#x` | 100000×20 | 1.58 ms | 1.59 ms | 1.65 ms | 1.00× |

* A reduction or scan of a bracket now runs as [one loop](DESIGN.md), so at
  1000×100 and above it is 7 to 20 times faster and close to the hand-written
  loop.
* **Small column sums still trail the hand loop.** At 100×10 the column sum is
  2.3 times faster than before, and takes 1.6 times as long as the hand loop.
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
| `(&x - &y) * &x + &y` | 4×4 | 32.1 ns | 23.0 ns | 1.39× |
| `(x - &y) * &y + &y` | 4×4 | 36.9 ns | 43.3 ns | 0.85× |
| `x * 2.0 + 1.0` | 4×4 | 27.0 ns | 28.5 ns | 0.95× |
| `(&x - &y) * &x + &y` | 100×10 | 541.0 ns | 278.6 ns | 1.94× |
| `(x - &y) * &y + &y` | 100×10 | 609.7 ns | 406.4 ns | 1.50× |
| `x * 2.0 + 1.0` | 100×10 | 391.9 ns | 283.0 ns | 1.38× |
| `(&x - &y) * &x + &y` | 1000×100 | 164.13 µs | 53.28 µs | 3.08× |
| `(x - &y) * &y + &y` | 1000×100 | 86.87 µs | 46.62 µs | 1.86× |
| `x * 2.0 + 1.0` | 1000×100 | 44.18 µs | 27.42 µs | 1.61× |
| `(&x - &y) * &x + &y` | 100000×20 | 11.44 ms | 1.57 ms | 7.29× |
| `(x - &y) * &y + &y` | 100000×20 | 3.22 ms | 1.07 ms | 3.02× |
| `x * 2.0 + 1.0` | 100000×20 | 1.20 ms | 610.73 µs | 1.96× |

* **At 4×4 an owned operand gains nothing** and can lose a few nanoseconds:
  the operators already made no array, and there is little arithmetic to save.

"Methods" is the same expression without `ag!`. The bracket is filled in one
loop; the transpose or the product after it is the same work both ways, so the
gain is smaller where that work is most of the time. `z` has two columns.
Measured on 2026-12-26 at 21:28 EST (load average 0.5 to 0.9).

| bracket in a longer expression | size | methods | ag! | methods ÷ ag! |
|---|---|---|---|---|
| `~((&x - &y) * &x + &y)` | 4×4 | 43.9 ns | 30.3 ns | 1.45× |
| `((&x - &y) * &x + &y) @ z` | 4×4 | 54.1 ns | 39.5 ns | 1.37× |
| `~((&x - &y) * &x + &y)` | 100×10 | 1.50 µs | 1.35 µs | 1.11× |
| `((&x - &y) * &x + &y) @ z` | 100×10 | 1.22 µs | 973.3 ns | 1.26× |
| `~((&x - &y) * &x + &y)` | 1000×100 | 350.28 µs | 228.21 µs | 1.53× |
| `((&x - &y) * &x + &y) @ z` | 1000×100 | 247.10 µs | 119.26 µs | 2.07× |
| `~((&x - &y) * &x + &y)` | 100000×20 | 26.18 ms | 19.05 ms | 1.37× |
| `((&x - &y) * &x + &y) @ z` | 100000×20 | 14.54 ms | 3.20 ms | 4.55× |

## Transpose

`~x` (`Array::transpose`) on its own, next to a copy of the same array, which
is the least a transpose can cost. "Before" is this branch's base
(`bot/arrayglyph/fuse-inner-brackets`, 22a1b9f), which transposes one element
at a time in output order; "after" moves the elements in 32×32 blocks, and
keeps the old loop for arrays of 64 elements or fewer. Each figure is from the
first of three runs of `cargo bench --bench versions`; the other two runs were
within about 10%.

Measured on 2026-12-27 at 15:29 EST (load average about 1.1).

| transpose | size | copy | before | after | before ÷ after |
|---|---|---|---|---|---|
| `~x` | 4×4 | 14.1 ns | 20.0 ns | 20.0 ns | 1.00× |
| `~x` | 100×10 | 75.5 ns | 950.0 ns | 573.3 ns | 1.66× |
| `~x` | 1000×100 | 21.78 µs | 160.11 µs | 64.25 µs | 2.49× |
| `~x` | 100000×20 | 1.10 ms | 7.91 ms | 1.75 ms | 4.52× |
| `~x` | 20×100000 | 1.15 ms | 2.73 ms | 1.67 ms | 1.63× |
| `~x` | 2000×2000 | 2.20 ms | 12.60 ms | 5.74 ms | 2.20× |

The same runs, for `~(...)`, where the transpose comes after a bracket:

| bracket in a longer expression | size | before (ag!) | after (ag!) |
|---|---|---|---|
| `~((&x - &y) * &x + &y)` | 4×4 | 29.8 ns | 29.9 ns |
| `~((&x - &y) * &x + &y)` | 100×10 | 1.24 µs | 840.8 ns |
| `~((&x - &y) * &x + &y)` | 1000×100 | 223.86 µs | 132.94 µs |
| `~((&x - &y) * &x + &y)` | 100000×20 | 19.00 ms | 10.85 ms |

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

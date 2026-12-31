//! The compile-time-shaped [`Array`] type.

use core::fmt;
use core::ops::{Index, IndexMut};

use crate::op::Dyadic;
use crate::view::Col;

/// An owned, row-major, `Vec`-backed 2-D array whose shape is part of its
/// type.
///
/// `ROWS` and `COLS` are const generics. Operations that need matching shapes
/// take the *same* const parameters, so a mismatch is a **compile error**,
/// not a runtime panic. Vectors are `1 × N` arrays; see [`Vector`].
///
/// ```
/// use arrayglyph::Array;
///
/// let a: Array<i32, 2, 3> = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
/// assert_eq!(a.shape(), (2, 3));
/// assert_eq!(a[(1, 2)], 6);
/// let b = &a + &a;
/// assert_eq!(b.row(0), &[2, 4, 6]);
/// ```
///
/// Mismatched shapes don't compile:
///
/// ```compile_fail,E0308
/// use arrayglyph::Array;
/// let a: Array<i32, 2, 3> = Array::splat(1);
/// let b: Array<i32, 3, 2> = Array::splat(1);
/// let _ = a + b; // ERROR: expected `Array<i32, 2, 3>`, found `Array<i32, 3, 2>`
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Array<T, const ROWS: usize, const COLS: usize> {
    /// Row-major storage. Invariant: `data.len() == ROWS * COLS`.
    data: Vec<T>,
}

/// A rank-1 array of length `N`, represented as a `1 × N` [`Array`].
///
/// ```
/// use arrayglyph::{Array, Vector};
/// let v: Vector<f64, 3> = Array::vector([1.0, 2.0, 3.0]);
/// assert_eq!(v[2], 3.0);
/// ```
pub type Vector<T, const N: usize> = Array<T, 1, N>;

/// Error returned by [`Array::from_vec`] when the runtime length doesn't match
/// the compile-time shape.
///
/// ```
/// use arrayglyph::{Array, ShapeError};
/// let err = Array::<i32, 2, 2>::from_vec(vec![1, 2, 3]).unwrap_err();
/// assert_eq!(err, ShapeError { expected: 4, found: 3 });
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeError {
    /// `ROWS * COLS` for the target type.
    pub expected: usize,
    /// Length of the `Vec` that was supplied.
    pub found: usize,
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "LENGTH ERROR: expected {} elements, found {}",
            self.expected, self.found
        )
    }
}

impl std::error::Error for ShapeError {}

/// `⍳N`: the vector `0 1 … N-1`. The index origin is 0, as in Rust.
///
/// ```
/// use arrayglyph::iota;
/// assert_eq!(iota::<4>().as_slice(), &[0, 1, 2, 3]);
/// ```
pub fn iota<const N: usize>() -> Vector<usize, N> {
    Array {
        data: (0..N).collect(),
    }
}

impl<T, const ROWS: usize, const COLS: usize> Array<T, ROWS, COLS> {
    /// The number of rows, known at compile time.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::<u8, 2, 5>::ROWS, 2);
    /// ```
    pub const ROWS: usize = ROWS;

    /// The number of columns, known at compile time.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::<u8, 2, 5>::COLS, 5);
    /// ```
    pub const COLS: usize = COLS;

    /// The total number of elements, `ROWS * COLS`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::<u8, 2, 5>::LEN, 10);
    /// ```
    pub const LEN: usize = ROWS * COLS;

    /// Builds an array from row-major data whose length is only known at
    /// runtime.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] if `data.len() != ROWS * COLS`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::<i32, 2, 2>::from_vec(vec![1, 2, 3, 4]).unwrap();
    /// assert_eq!(m[(1, 0)], 3);
    /// ```
    pub fn from_vec(data: Vec<T>) -> Result<Self, ShapeError> {
        if data.len() == ROWS * COLS {
            Ok(Self { data })
        } else {
            Err(ShapeError {
                expected: ROWS * COLS,
                found: data.len(),
            })
        }
    }

    /// Builds an array from nested fixed-size arrays. The shape is checked at
    /// compile time.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.shape(), (2, 3));
    /// ```
    ///
    /// Ragged literals don't compile:
    ///
    /// ```compile_fail,E0308
    /// use arrayglyph::Array;
    /// let m: Array<i32, 2, 3> = Array::from_rows([[1, 2, 3], [4, 5]]);
    /// ```
    pub fn from_rows(rows: [[T; COLS]; ROWS]) -> Self {
        Self {
            data: rows.into_iter().flatten().collect(),
        }
    }

    /// Builds an array by calling `f(row, col)` for each position, in
    /// row-major order.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let eye: Array<i32, 3, 3> = Array::from_fn(|r, c| i32::from(r == c));
    /// assert_eq!(eye.row(1), &[0, 1, 0]);
    /// ```
    pub fn from_fn(mut f: impl FnMut(usize, usize) -> T) -> Self {
        let mut data = Vec::with_capacity(ROWS * COLS);
        for r in 0..ROWS {
            for c in 0..COLS {
                data.push(f(r, c));
            }
        }
        Self { data }
    }

    /// `⍴x`: the shape as `(rows, cols)`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m: Array<u8, 4, 2> = Array::splat(0);
    /// assert_eq!(m.shape(), (4, 2));
    /// ```
    pub const fn shape(&self) -> (usize, usize) {
        (ROWS, COLS)
    }

    /// Returns the total number of elements.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::<u8, 4, 2>::splat(0).len(), 8);
    /// ```
    pub const fn len(&self) -> usize {
        ROWS * COLS
    }

    /// Returns `true` if the array has no elements.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert!(Array::<u8, 0, 3>::splat(0).is_empty());
    /// ```
    pub const fn is_empty(&self) -> bool {
        ROWS * COLS == 0
    }

    /// Borrows the row-major storage.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::from_rows([[1, 2], [3, 4]]).as_slice(), &[1, 2, 3, 4]);
    /// ```
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    /// Mutably borrows the row-major storage. The length can't change, so the
    /// shape invariant holds.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut m = Array::from_rows([[1, 2], [3, 4]]);
    /// m.as_mut_slice()[3] = 9;
    /// assert_eq!(m[(1, 1)], 9);
    /// ```
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }

    /// Consumes the array and returns its row-major storage.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::vector([1, 2]).into_vec(), vec![1, 2]);
    /// ```
    pub fn into_vec(self) -> Vec<T> {
        self.data
    }

    /// Iterates over every element in row-major order.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(m.iter().sum::<i32>(), 10);
    /// ```
    pub fn iter(&self) -> core::slice::Iter<'_, T> {
        self.data.iter()
    }

    /// Mutably iterates over every element in row-major order.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut m = Array::from_rows([[1, 2], [3, 4]]);
    /// m.iter_mut().for_each(|x| *x *= 10);
    /// assert_eq!(m.row(1), &[30, 40]);
    /// ```
    pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }

    /// Returns the element at `(row, col)`, or `None` if it is out of bounds.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(m.get(0, 1), Some(&2));
    /// assert_eq!(m.get(0, 2), None);
    /// ```
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < ROWS && col < COLS {
            self.data.get(row * COLS + col)
        } else {
            None
        }
    }

    /// Mutable version of [`get`](Self::get).
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut m = Array::from_rows([[1, 2], [3, 4]]);
    /// *m.get_mut(1, 0).unwrap() = 7;
    /// assert_eq!(m[(1, 0)], 7);
    /// ```
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < ROWS && col < COLS {
            self.data.get_mut(row * COLS + col)
        } else {
            None
        }
    }

    /// Borrows row `i` as a contiguous slice of length `COLS`.
    ///
    /// # Panics
    ///
    /// Panics if `i >= ROWS`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(m.row(1), &[3, 4]);
    /// ```
    pub fn row(&self, i: usize) -> &[T] {
        assert!(i < ROWS, "row index {i} out of bounds for {ROWS} rows");
        &self.data[i * COLS..(i + 1) * COLS]
    }

    /// Mutably borrows row `i`.
    ///
    /// # Panics
    ///
    /// Panics if `i >= ROWS`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut m = Array::from_rows([[1, 2], [3, 4]]);
    /// m.row_mut(0).reverse();
    /// assert_eq!(m.row(0), &[2, 1]);
    /// ```
    pub fn row_mut(&mut self, i: usize) -> &mut [T] {
        assert!(i < ROWS, "row index {i} out of bounds for {ROWS} rows");
        &mut self.data[i * COLS..(i + 1) * COLS]
    }

    /// Iterates over the rows as slices.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let sums: Vec<i32> = m.rows().map(|r| r.iter().sum()).collect();
    /// assert_eq!(sums, vec![3, 7]);
    /// ```
    pub fn rows(&self) -> impl DoubleEndedIterator<Item = &[T]> + ExactSizeIterator {
        let data = &self.data;
        (0..ROWS).map(move |i| &data[i * COLS..(i + 1) * COLS])
    }

    /// Borrows column `j` as a strided [`Col`] view.
    ///
    /// # Panics
    ///
    /// Panics if `j >= COLS`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(m.col(1).to_vec(), vec![2, 4]);
    /// ```
    pub fn col(&self, j: usize) -> Col<'_, T> {
        assert!(
            j < COLS,
            "column index {j} out of bounds for {COLS} columns"
        );
        Col::new(&self.data, j, COLS, ROWS)
    }

    /// Iterates over the columns as [`Col`] views.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let sums: Vec<i32> = m.cols().map(|c| c.iter().sum()).collect();
    /// assert_eq!(sums, vec![4, 6]);
    /// ```
    pub fn cols(&self) -> impl DoubleEndedIterator<Item = Col<'_, T>> + ExactSizeIterator {
        let data = &self.data;
        (0..COLS).map(move |j| Col::new(data, j, COLS, ROWS))
    }

    /// Applies `f` to every element. The result has the same shape.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let v = Array::vector([1, 2, 3]).map(|x| x * x);
    /// assert_eq!(v.as_slice(), &[1, 4, 9]);
    /// ```
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Array<U, ROWS, COLS> {
        Array {
            data: self.data.into_iter().map(f).collect(),
        }
    }

    /// `a f b`: combines two arrays of the **same shape** elementwise with
    /// a [`Dyadic`] function.
    ///
    /// ```
    /// use arrayglyph::{op::Max, Array};
    /// let a = Array::vector([1, 5, 3]);
    /// let b = Array::vector([4, 2, 6]);
    /// assert_eq!(a.zip_with(&b, Max).as_slice(), &[4, 5, 6]);
    /// ```
    ///
    /// ```compile_fail,E0308
    /// use arrayglyph::{op::Add, Array};
    /// let a = Array::vector([1, 2, 3]);
    /// let b = Array::vector([1, 2]);
    /// let _ = a.zip_with(&b, Add); // ERROR: shapes 1×3 and 1×2 differ
    /// ```
    pub fn zip_with<O: Dyadic<T>>(&self, other: &Self, _op: O) -> Self
    where
        T: Clone,
    {
        Self {
            data: self
                .data
                .iter()
                .zip(&other.data)
                .map(|(a, b)| O::apply(a.clone(), b.clone()))
                .collect(),
        }
    }

    /// `⍉x`: transpose.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// let t: Array<i32, 3, 2> = m.transpose();
    /// assert_eq!(t.row(0), &[1, 4]);
    /// ```
    pub fn transpose(&self) -> Array<T, COLS, ROWS>
    where
        T: Clone,
    {
        // Elements are moved in blocks of BLOCK×BLOCK, so that the reads of
        // one block stay in cache while its columns are written out. Each
        // block writes a run of one output row at a time.
        const BLOCK: usize = 32;
        let src = &self.data;
        if ROWS * COLS <= 64 {
            return Array::from_fn(|r, c| src[c * COLS + r].clone());
        }
        // More than 64 elements, so there is a first one.
        let first = &src[0];
        let mut data = vec![first.clone(); ROWS * COLS];
        let mut c0 = 0;
        while c0 < COLS {
            let c1 = (c0 + BLOCK).min(COLS);
            let mut r0 = 0;
            while r0 < ROWS {
                let r1 = (r0 + BLOCK).min(ROWS);
                for c in c0..c1 {
                    // Output row `c`, columns `r0..r1`.
                    for (k, d) in data[c * ROWS + r0..c * ROWS + r1].iter_mut().enumerate() {
                        *d = src[(r0 + k) * COLS + c].clone();
                    }
                }
                r0 += BLOCK;
            }
            c0 += BLOCK;
        }
        Array { data }
    }

    /// `R2 C2⍴x`: reinterprets the data with a new shape. The element count
    /// must be equal, and this is checked **at compile time**.
    ///
    /// ```
    /// use arrayglyph::iota;
    /// let m = iota::<6>().reshape::<2, 3>();
    /// assert_eq!(m.row(1), &[3, 4, 5]);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::iota;
    /// let _ = iota::<6>().reshape::<4, 2>(); // ERROR: 6 != 8 elements
    /// ```
    pub fn reshape<const R2: usize, const C2: usize>(self) -> Array<T, R2, C2> {
        const {
            assert!(
                ROWS * COLS == R2 * C2,
                "reshape: element count must be preserved (ROWS*COLS == R2*C2)"
            )
        };
        Array { data: self.data }
    }

    /// `a +.× b`: matrix product. The inner dimensions must match **at
    /// compile time**: `(R × C) · (C × K) → (R × K)`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let a = Array::from_rows([[1, 2], [3, 4]]);
    /// let b = Array::from_rows([[5, 6, 7], [8, 9, 10]]);
    /// let c: Array<i32, 2, 3> = a.matmul(&b);
    /// assert_eq!(c.row(0), &[21, 24, 27]);
    /// ```
    ///
    /// Each element is `T::default()` plus the products `self[(r, c)] *
    /// other[(c, k)]`, added in order of `c`. Larger products walk rows of
    /// both inputs, which is kinder to the cache; a one-column result and
    /// matrices up to 3 × 3 use one dot product per element. The two orders
    /// do the same additions per element, so integer and floating-point
    /// results are the same from either (except that Rust does not specify
    /// which NaN payload an operation returns). Timings are in
    /// `BENCHMARKS.md`.
    ///
    /// ```compile_fail,E0308
    /// use arrayglyph::Array;
    /// let a: Array<i32, 2, 3> = Array::splat(1);
    /// let b: Array<i32, 2, 3> = Array::splat(1);
    /// let _ = a.matmul(&b); // ERROR: inner dimensions 3 and 2 differ
    /// ```
    pub fn matmul<const K: usize>(&self, other: &Array<T, COLS, K>) -> Array<T, ROWS, K>
    where
        T: Clone + Default + core::ops::Add<Output = T> + core::ops::Mul<Output = T>,
    {
        // Two loop orders that give the same result. Both add the terms of
        // each element in order of `c`, starting from `T::default()`.
        //
        // One dot product per element wins when the result is a column
        // (`other` is then already contiguous) and for very small matrices.
        if K == 1 || (ROWS <= 3 && COLS <= 3 && K <= 3) {
            return Array::from_fn(|r, k| {
                (0..COLS).fold(T::default(), |acc, c| {
                    acc + self.data[r * COLS + c].clone() * other.data[c * K + k].clone()
                })
            });
        }
        // Otherwise: a row of `self`, a row of `other`, then along both rows,
        // so every inner step reads and writes neighbouring elements.
        // `max(1)`: a chunk size of zero panics, and then there is no data.
        let mut data = vec![T::default(); ROWS * K];
        let out_rows = data.chunks_exact_mut(K.max(1));
        for (out, left) in out_rows.zip(self.data.chunks_exact(COLS.max(1))) {
            for (a, right) in left.iter().zip(other.data.chunks_exact(K.max(1))) {
                for (sum, b) in out.iter_mut().zip(right) {
                    *sum = core::mem::take(sum) + a.clone() * b.clone();
                }
            }
        }
        Array { data }
    }

    /// `f⌿ x`: reduces along **axis 0**, down each column, as a **left
    /// fold**: `f⌿` over rows `a b c` is `(a f b) f c`, element by element.
    /// An `R × C` array becomes `1 × C`. This is the default axis, so
    /// `reduce!(+, m)` gives column totals.
    ///
    /// For associative ops (`+ × ⌈ ⌊`) the fold direction doesn't matter.
    /// For `-` and `÷` it does, and arrayglyph folds left (like
    /// [`Iterator::reduce`]) where APL folds right.
    ///
    /// For the other axis use [`reduce_axis`](Array::reduce_axis)`::<1>`.
    ///
    /// ```
    /// use arrayglyph::{op::{Add, Max}, Array};
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.reduce(Add).as_slice(), &[5, 7, 9]); // 1×3
    /// assert_eq!(m.reduce(Max).shape(), (1, 3));
    /// ```
    ///
    /// Axis 0 must have at least two rows. Reducing a 1-row array (such as a
    /// [`Vector`](crate::Vector)) down its columns would return it unchanged,
    /// which is almost always a mistake, so it is a compile error. Reduce a
    /// vector with `reduce_axis::<1>`:
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::{op::Add, Array};
    /// let v = Array::vector([1, 2, 3]);
    /// let _ = v.reduce(Add); // ERROR: axis 0 of a 1-row array; use axis 1
    /// ```
    pub fn reduce<O: Dyadic<T>>(&self, op: O) -> Array<T, 1, COLS>
    where
        T: Clone,
    {
        <Axis<0> as AlongAxis<T, ROWS, COLS>>::reduce(self, op)
    }

    /// `f/ x` (axis 1) or `f⌿ x` (axis 0): reduces along `AXIS` as a left
    /// fold. `AXIS = 0` goes down each column (`R × C → 1 × C`, the same as
    /// [`reduce`](Array::reduce)); `AXIS = 1` goes along each row
    /// (`R × C → R × 1`). The reduced axis is kept with length 1, so
    /// reducing both axes is two calls, and a vector's total is
    /// `.reduce_axis::<1>(op).item()`.
    ///
    /// ```
    /// use arrayglyph::{op::{Add, Sub}, Array};
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.reduce_axis::<0>(Add).as_slice(), &[5, 7, 9]);
    /// assert_eq!(m.reduce_axis::<1>(Add).as_slice(), &[6, 15]);
    /// // Grand total: one axis, then the other.
    /// assert_eq!(m.reduce(Add).reduce_axis::<1>(Add).item(), 21);
    /// // Left fold: -/ 1 2 3  =  (1 - 2) - 3  =  -4
    /// assert_eq!(Array::vector([1, 2, 3]).reduce_axis::<1>(Sub).item(), -4);
    /// ```
    ///
    /// Arrays have two axes, so any other `AXIS` is a compile error:
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::{op::Add, Array};
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let _ = m.reduce_axis::<2>(Add); // ERROR: no axis 2
    /// ```
    ///
    /// Reducing a length-1 axis is a no-op, and therefore a compile error:
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::{op::Add, Array};
    /// let col: Array<i32, 3, 1> = Array::splat(1);
    /// let _ = col.reduce_axis::<1>(Add); // ERROR: axis 1 has length 1
    /// ```
    pub fn reduce_axis<const AXIS: usize>(
        &self,
        op: impl Dyadic<T>,
    ) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::reduce(self, op)
    }

    /// `f⍀ x`: scans along **axis 0**, down each column (the default axis).
    /// Row `i` of the result is `f⌿` of rows `0..=i`: running totals per
    /// column. The shape doesn't change. Computed in O(n) for every op.
    ///
    /// ```
    /// use arrayglyph::{op::Add, Array};
    /// let m = Array::from_rows([[1, 2], [3, 4], [5, 6]]);
    /// assert_eq!(m.scan(Add).as_slice(), &[1, 2, 4, 6, 9, 12]);
    /// ```
    ///
    /// Like [`reduce`](Array::reduce), axis 0 needs at least two rows; scan
    /// a vector with `scan_axis::<1>`:
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::{op::Add, Array};
    /// let _ = Array::vector([1, 2, 3]).scan(Add); // ERROR: use axis 1
    /// ```
    pub fn scan<O: Dyadic<T>>(&self, op: O) -> Self
    where
        T: Clone,
    {
        <Axis<0> as AlongAxis<T, ROWS, COLS>>::scan(self, op)
    }

    /// `f\ x` (axis 1) or `f⍀ x` (axis 0): scans along `AXIS`. Element `i`
    /// along the axis is the left fold of elements `0..=i`.
    ///
    /// ```
    /// use arrayglyph::{op::{Add, Sub}, Array};
    /// assert_eq!(Array::vector([1, 2, 3, 4]).scan_axis::<1>(Add).as_slice(), &[1, 3, 6, 10]);
    /// // -\ 1 2 3  is  1, 1-2, (1-2)-3  =  1 ¯1 ¯4
    /// assert_eq!(Array::vector([1, 2, 3]).scan_axis::<1>(Sub).as_slice(), &[1, -1, -4]);
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::{op::Add, Array};
    /// let _ = Array::from_rows([[1, 2], [3, 4]]).scan_axis::<7>(Add); // ERROR
    /// ```
    pub fn scan_axis<const AXIS: usize>(&self, op: impl Dyadic<T>) -> Self
    where
        T: Clone,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::scan(self, op)
    }

    /// `+⌿m` / `+/m`: the sum along `AXIS`, a named shorthand
    /// for [`reduce_axis`](Array::reduce_axis)`::<AXIS>(Add)`. `AXIS = 0` goes
    /// down each column (`R × C → 1 × C`), `AXIS = 1` along each row
    /// (`R × C → R × 1`). The axis is always written, so the result shape
    /// is visible in the code and checked at compile time.
    ///
    /// This is the printer's default (method-style) output for `+⌿` and
    /// `+/`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.sum::<0>().as_slice(), &[5, 7, 9]); // +⌿m
    /// assert_eq!(m.sum::<1>().as_slice(), &[6, 15]); // +/m
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let _ = m.sum::<2>(); // ERROR: arrays have axes 0 and 1 only
    /// ```
    pub fn sum<const AXIS: usize>(&self) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone + core::ops::Add<Output = T>,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::reduce(self, crate::op::Add)
    }

    /// `×⌿m` / `×/m`: the product along `AXIS`, a named shorthand
    /// for [`reduce_axis`](Array::reduce_axis)`::<AXIS>(Mul)`. `AXIS = 0` goes
    /// down each column (`R × C → 1 × C`), `AXIS = 1` along each row
    /// (`R × C → R × 1`). The axis is always written, so the result shape
    /// is visible in the code and checked at compile time.
    ///
    /// This is the printer's default (method-style) output for `×⌿` and
    /// `×/`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.prod::<0>().as_slice(), &[4, 10, 18]); // ×⌿m
    /// assert_eq!(m.prod::<1>().as_slice(), &[6, 120]); // ×/m
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let _ = m.prod::<2>(); // ERROR: arrays have axes 0 and 1 only
    /// ```
    pub fn prod<const AXIS: usize>(&self) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone + core::ops::Mul<Output = T>,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::reduce(self, crate::op::Mul)
    }

    /// `⌈⌿m` / `⌈/m`: the maximum along `AXIS`, a named shorthand
    /// for [`reduce_axis`](Array::reduce_axis)`::<AXIS>(Max)`. `AXIS = 0` goes
    /// down each column (`R × C → 1 × C`), `AXIS = 1` along each row
    /// (`R × C → R × 1`). The axis is always written, so the result shape
    /// is visible in the code and checked at compile time.
    ///
    /// Inherent, so it takes precedence over [`Ord::max`]-style methods.
    ///
    /// This is the printer's default (method-style) output for `⌈⌿` and
    /// `⌈/`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.max::<0>().as_slice(), &[4, 5, 6]); // ⌈⌿m
    /// assert_eq!(m.max::<1>().as_slice(), &[3, 6]); // ⌈/m
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let _ = m.max::<2>(); // ERROR: arrays have axes 0 and 1 only
    /// ```
    pub fn max<const AXIS: usize>(&self) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone + PartialOrd,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::reduce(self, crate::op::Max)
    }

    /// `⌊⌿m` / `⌊/m`: the minimum along `AXIS`, a named shorthand
    /// for [`reduce_axis`](Array::reduce_axis)`::<AXIS>(Min)`. `AXIS = 0` goes
    /// down each column (`R × C → 1 × C`), `AXIS = 1` along each row
    /// (`R × C → R × 1`). The axis is always written, so the result shape
    /// is visible in the code and checked at compile time.
    ///
    /// This is the printer's default (method-style) output for `⌊⌿` and
    /// `⌊/`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.min::<0>().as_slice(), &[1, 2, 3]); // ⌊⌿m
    /// assert_eq!(m.min::<1>().as_slice(), &[1, 4]); // ⌊/m
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// let _ = m.min::<2>(); // ERROR: arrays have axes 0 and 1 only
    /// ```
    pub fn min<const AXIS: usize>(&self) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone + PartialOrd,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::reduce(self, crate::op::Min)
    }

    /// `+⍀m` / `+\m`: the running sum along `AXIS`, a named
    /// shorthand for [`scan_axis`](Array::scan_axis)`::<AXIS>(Add)`. The shape
    /// doesn't change. This is the printer's default output for `+⍀`
    /// and `+\`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.cumsum::<0>().as_slice(), &[1, 2, 3, 5, 7, 9]); // +⍀m
    /// assert_eq!(m.cumsum::<1>().as_slice(), &[1, 3, 6, 4, 9, 15]); // +\m
    /// ```
    pub fn cumsum<const AXIS: usize>(&self) -> Self
    where
        T: Clone + core::ops::Add<Output = T>,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::scan(self, crate::op::Add)
    }

    /// `×⍀m` / `×\m`: the running product along `AXIS`, a named
    /// shorthand for [`scan_axis`](Array::scan_axis)`::<AXIS>(Mul)`. The shape
    /// doesn't change. This is the printer's default output for `×⍀`
    /// and `×\`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.cumprod::<0>().as_slice(), &[1, 2, 3, 4, 10, 18]); // ×⍀m
    /// assert_eq!(m.cumprod::<1>().as_slice(), &[1, 2, 6, 4, 20, 120]); // ×\m
    /// ```
    pub fn cumprod<const AXIS: usize>(&self) -> Self
    where
        T: Clone + core::ops::Mul<Output = T>,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::scan(self, crate::op::Mul)
    }

    /// `⌈⍀m` / `⌈\m`: the running maximum along `AXIS`, a named
    /// shorthand for [`scan_axis`](Array::scan_axis)`::<AXIS>(Max)`. The shape
    /// doesn't change. This is the printer's default output for `⌈⍀`
    /// and `⌈\`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.cummax::<0>().as_slice(), &[1, 2, 3, 4, 5, 6]); // ⌈⍀m
    /// assert_eq!(m.cummax::<1>().as_slice(), &[1, 2, 3, 4, 5, 6]); // ⌈\m
    /// ```
    pub fn cummax<const AXIS: usize>(&self) -> Self
    where
        T: Clone + PartialOrd,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::scan(self, crate::op::Max)
    }

    /// `⌊⍀m` / `⌊\m`: the running minimum along `AXIS`, a named
    /// shorthand for [`scan_axis`](Array::scan_axis)`::<AXIS>(Min)`. The shape
    /// doesn't change. This is the printer's default output for `⌊⍀`
    /// and `⌊\`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// assert_eq!(m.cummin::<0>().as_slice(), &[1, 2, 3, 1, 2, 3]); // ⌊⍀m
    /// assert_eq!(m.cummin::<1>().as_slice(), &[1, 1, 1, 4, 4, 4]); // ⌊\m
    /// ```
    pub fn cummin<const AXIS: usize>(&self) -> Self
    where
        T: Clone + PartialOrd,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::scan(self, crate::op::Min)
    }

    /// The arithmetic mean along `AXIS`: `0` gives per-column means
    /// (`R × C → 1 × C`), `1` per-row means (`R × C → R × 1`). The axis is
    /// always written (`m.mean::<0>()`), like the other named reductions.
    /// In glyphs, `+⌿m ÷ R`. For integers the division truncates, as Rust's
    /// `/` does. The axis length must fit in a `u16`, so that `T::from`
    /// works for `f32` as well as `f64`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1.0, 3.0], [10.0, 30.0]]);
    /// assert_eq!(m.mean::<0>().as_slice(), &[5.5, 16.5]);
    /// assert_eq!(m.mean::<1>().as_slice(), &[2.0, 20.0]);
    /// assert_eq!(Array::vector([2.0_f32, 4.0, 9.0]).mean::<1>().item(), 5.0);
    /// ```
    ///
    /// A vector's axis 0 has length 1, so it needs `mean::<1>()`:
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::Array;
    /// let _ = Array::vector([1.0, 2.0]).mean::<0>(); // ERROR: use axis 1
    /// ```
    pub fn mean<const AXIS: usize>(&self) -> <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::Reduced
    where
        T: Clone + core::ops::Add<Output = T> + core::ops::Div<Output = T> + From<u16>,
        Axis<AXIS>: AlongAxis<T, ROWS, COLS>,
    {
        <Axis<AXIS> as AlongAxis<T, ROWS, COLS>>::mean(self)
    }
}

/// A type-level axis number, used by [`Array::reduce_axis`] and
/// [`Array::scan_axis`] (and by the bracketed axis in [`reduce!`](crate::reduce)`(+[N], m)`
/// and [`scan!`](crate::scan), and the named methods such as
/// [`Array::sum`]). `Axis<0>` runs down the columns (the rows axis,
/// like APL's first axis `⌿`) and `Axis<1>` runs along each row (APL's last
/// axis `/`). Only those two implement [`AlongAxis`].
///
/// ```
/// use arrayglyph::{Array, Axis, AlongAxis, op::Add};
/// let m = Array::from_rows([[1, 2], [3, 4]]);
/// assert_eq!(<Axis<1> as AlongAxis<_, 2, 2>>::reduce(&m, Add).as_slice(), &[3, 7]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Axis<const N: usize>;

/// Reduction and scan along one axis of an `R × C` array. Implemented only
/// for [`Axis<0>`] and [`Axis<1>`]; the reduced shape is the associated
/// type, so the result shape is known at compile time.
///
/// Both impls require the axis to have length at least 2 (checked at compile
/// time): reducing or scanning a length-1 axis returns the input unchanged,
/// which in practice means the wrong axis was picked.
///
/// ```
/// use arrayglyph::{Array, Axis, AlongAxis, op::Add};
/// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
/// let cols: Array<i32, 1, 3> = <Axis<0> as AlongAxis<_, 2, 3>>::reduce(&m, Add);
/// assert_eq!(cols.as_slice(), &[5, 7, 9]);
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an axis of a 2-D array",
    label = "use axis 0 (down columns) or axis 1 (along rows)",
    note = "arrayglyph arrays have exactly two axes: 0 (rows axis, `⌿`) and 1 (columns axis, `/`)"
)]
pub trait AlongAxis<T, const ROWS: usize, const COLS: usize> {
    /// The shape after reducing this axis to length 1.
    type Reduced;
    /// Left-fold reduction along this axis.
    fn reduce<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, op: O) -> Self::Reduced
    where
        T: Clone;
    /// Running left fold along this axis.
    fn scan<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, op: O) -> Array<T, ROWS, COLS>
    where
        T: Clone;
    /// Arithmetic mean along this axis: the `+` reduction divided by the
    /// axis length.
    fn mean(a: &Array<T, ROWS, COLS>) -> Self::Reduced
    where
        T: Clone + core::ops::Add<Output = T> + core::ops::Div<Output = T> + From<u16>;
}

/// The axis length as a `T`, for means. Checked at compile time to fit `u16`.
fn axis_len<T: From<u16>, const N: usize>() -> T {
    const { assert!(N <= u16::MAX as usize, "mean: axis longer than u16::MAX") };
    T::from(N as u16)
}

impl<T, const ROWS: usize, const COLS: usize> AlongAxis<T, ROWS, COLS> for Axis<0> {
    type Reduced = Array<T, 1, COLS>;

    fn mean(a: &Array<T, ROWS, COLS>) -> Self::Reduced
    where
        T: Clone + core::ops::Add<Output = T> + core::ops::Div<Output = T> + From<u16>,
    {
        let n: T = axis_len::<T, ROWS>();
        let sums = Self::reduce(a, crate::op::Add);
        sums.map(|x| x / n.clone())
    }

    fn reduce<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, _op: O) -> Self::Reduced
    where
        T: Clone,
    {
        const {
            assert!(
                ROWS >= 2,
                "reduce along axis 0 needs at least 2 rows: a 1-row array (such as a \
                 vector) is unchanged by it; use axis 1, e.g. `reduce!(+[1], v)` or `v.sum::<1>()`"
            )
        };
        // One accumulator per column. Two rows go in per pass, which halves
        // the loads and stores of the accumulators; each column still folds
        // from the top down. Folding by value moves each accumulator through
        // `O::apply` without cloning it, and the collect reuses the buffer.
        let mut rows = a.rows();
        let mut acc: Vec<T> = rows.next().expect("ROWS >= 2").to_vec();
        while let Some(row) = rows.next() {
            acc = match rows.next() {
                Some(next) => acc
                    .into_iter()
                    .zip(row)
                    .zip(next)
                    .map(|((x, y), z)| O::apply(O::apply(x, y.clone()), z.clone()))
                    .collect(),
                None => acc
                    .into_iter()
                    .zip(row)
                    .map(|(x, y)| O::apply(x, y.clone()))
                    .collect(),
            };
        }
        Array { data: acc }
    }

    fn scan<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, _op: O) -> Array<T, ROWS, COLS>
    where
        T: Clone,
    {
        const {
            assert!(
                ROWS >= 2,
                "scan along axis 0 needs at least 2 rows: a 1-row array (such as a \
                 vector) is unchanged by it; use axis 1, e.g. `reduce!(+[1], v)` or `v.sum::<1>()`"
            )
        };
        // Small arrays: building the result one element at a time is as
        // fast or faster, and avoids the slower path measured below about
        // 100 elements.
        if ROWS * COLS <= 100 {
            let mut data: Vec<T> = Vec::with_capacity(ROWS * COLS);
            data.extend_from_slice(a.row(0));
            for i in 1..ROWS {
                for (j, x) in a.row(i).iter().enumerate() {
                    let next = O::apply(data[(i - 1) * COLS + j].clone(), x.clone());
                    data.push(next);
                }
            }
            return Array { data };
        }
        // Copy the array, then fold each row into the one below it. The
        // previous row is already the running result, and the fold still
        // goes from the top down, one column at a time.
        let mut data = a.data.clone();
        for r in 1..ROWS {
            let (above, below) = data.split_at_mut(r * COLS);
            let prev = &above[(r - 1) * COLS..r * COLS];
            for (x, p) in below[..COLS].iter_mut().zip(prev) {
                *x = O::apply(p.clone(), x.clone());
            }
        }
        Array { data }
    }
}

impl<T, const ROWS: usize, const COLS: usize> AlongAxis<T, ROWS, COLS> for Axis<1> {
    type Reduced = Array<T, ROWS, 1>;

    fn mean(a: &Array<T, ROWS, COLS>) -> Self::Reduced
    where
        T: Clone + core::ops::Add<Output = T> + core::ops::Div<Output = T> + From<u16>,
    {
        let n: T = axis_len::<T, COLS>();
        let sums = Self::reduce(a, crate::op::Add);
        sums.map(|x| x / n.clone())
    }

    fn reduce<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, _op: O) -> Self::Reduced
    where
        T: Clone,
    {
        const {
            assert!(
                COLS >= 2,
                "reduce along axis 1 needs at least 2 columns: a 1-column array is \
                 unchanged by it; use axis 0, e.g. `reduce!(+[0], m)` or `m.sum::<0>()`"
            )
        };
        Array {
            data: a
                .rows()
                .map(|row| row.iter().cloned().reduce(O::apply).expect("COLS >= 2"))
                .collect(),
        }
    }

    fn scan<O: Dyadic<T>>(a: &Array<T, ROWS, COLS>, _op: O) -> Array<T, ROWS, COLS>
    where
        T: Clone,
    {
        const {
            assert!(
                COLS >= 2,
                "scan along axis 1 needs at least 2 columns: a 1-column array is \
                 unchanged by it; use axis 0, e.g. `reduce!(+[0], m)` or `m.sum::<0>()`"
            )
        };
        // Small arrays keep the earlier loop, which measured as fast or
        // faster up to about 100 elements. Along axis 1 the earlier loop is
        // also faster for a few wide shapes just over 100 elements: 6 to 9
        // rows, fewer than 20 columns, and at most 114 elements (6x17, 6x18,
        // 6x19, 7x15, 7x16, 8x13 and 9x12). Copying and then folding in
        // place measured about 15% slower there.
        if ROWS * COLS <= 100 || ((6..=9).contains(&ROWS) && COLS < 20 && ROWS * COLS <= 114) {
            let mut data = Vec::with_capacity(ROWS * COLS);
            for row in a.rows() {
                let mut it = row.iter().cloned();
                let first = it.next().expect("COLS >= 2");
                data.push(first.clone());
                data.extend(it.scan(first, |acc, x| {
                    *acc = O::apply(acc.clone(), x);
                    Some(acc.clone())
                }));
            }
            return Array { data };
        }
        // Copy the array, then fold each row in place from the left. COLS
        // is at least 2, so the chunk size is never zero.
        let mut data = a.data.clone();
        for row in data.chunks_exact_mut(COLS) {
            for i in 1..COLS {
                row[i] = O::apply(row[i - 1].clone(), row[i].clone());
            }
        }
        Array { data }
    }
}

impl<T: Clone, const ROWS: usize, const COLS: usize> Array<T, ROWS, COLS> {
    /// Fills the whole array with `value`. This is APL scalar extension.
    /// The shape usually comes from type inference.
    ///
    /// ```
    /// use arrayglyph::{op::Mul, Array};
    /// let v = Array::vector([1, 2, 3]);
    /// let doubled = Array::splat(2).zip_with(&v, Mul); // shape inferred as 1×3
    /// assert_eq!(doubled.as_slice(), &[2, 4, 6]);
    /// ```
    pub fn splat(value: T) -> Self {
        Self {
            data: vec![value; ROWS * COLS],
        }
    }

    /// Stretches length-1 axes to a larger shape, like NumPy's
    /// `broadcast_to`. A `1 × C` row repeats down `R2` rows; an `R × 1`
    /// column repeats across `C2` columns. Axes that aren't length 1 must
    /// already match; that is checked at compile time.
    ///
    /// This is what makes "subtract the column means" type-check: the means
    /// are `1 × C`, the data is `R × C`.
    ///
    /// ```
    /// use arrayglyph::{op::Sub, Array};
    /// let m = Array::from_rows([[1, 2, 3], [4, 5, 6]]);
    /// let first_row = Array::vector([1, 2, 3]);
    /// // Shape R2 × C2 is inferred from `zip_with`'s other operand (2×3).
    /// let shifted = m.zip_with(&first_row.broadcast(), Sub);
    /// assert_eq!(shifted.as_slice(), &[0, 0, 0, 3, 3, 3]);
    ///
    /// let col: Array<i32, 2, 1> = Array::from_rows([[10], [20]]);
    /// assert_eq!(col.broadcast::<2, 3>().as_slice(), &[10, 10, 10, 20, 20, 20]);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// use arrayglyph::Array;
    /// let v = Array::vector([1, 2, 3]);
    /// let _ = v.broadcast::<2, 4>(); // ERROR: 3 columns can't become 4
    /// ```
    #[inline]
    pub fn broadcast<const R2: usize, const C2: usize>(&self) -> Array<T, R2, C2> {
        const {
            assert!(
                (ROWS == R2 || ROWS == 1) && (COLS == C2 || COLS == 1),
                "broadcast: each axis must already match or have length 1"
            )
        };
        // Small results keep the element-by-element loop. Repeating one
        // narrow row starts to pay off later than the other bulk copies.
        let narrow_row = ROWS == 1 && COLS != 1 && R2 != 1 && C2 < 8;
        let limit = if narrow_row { 32 } else { 16 };
        if R2 * C2 <= limit {
            return Array::from_fn(|r, c| {
                let (sr, sc) = (if ROWS == 1 { 0 } else { r }, if COLS == 1 { 0 } else { c });
                self.data[sr * COLS + sc].clone()
            });
        }
        self.broadcast_bulk::<R2, C2>()
    }

    // Kept separate so that the small-array path can still be inlined.
    fn broadcast_bulk<const R2: usize, const C2: usize>(&self) -> Array<T, R2, C2> {
        let len = R2 * C2;
        if ROWS == 1 && COLS == 1 {
            return Array {
                data: vec![self.data[0].clone(); len],
            };
        }
        if ROWS == R2 && COLS == C2 {
            return Array {
                data: self.data.clone(),
            };
        }
        let mut data = Vec::with_capacity(len);
        if COLS == C2 {
            // A single row, repeated down the rows. Each pass doubles what
            // is already written, so narrow rows are not copied one at a time.
            data.extend_from_slice(&self.data);
            while data.len() < len {
                let n = data.len().min(len - data.len());
                data.extend_from_within(..n);
            }
        } else {
            // A single column: each element fills one row.
            for value in &self.data {
                data.extend(core::iter::repeat_n(value, C2).cloned());
            }
        }
        Array { data }
    }
}

impl<T: Default, const ROWS: usize, const COLS: usize> Default for Array<T, ROWS, COLS> {
    /// Fills the array with `T::default()`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let z: Array<f32, 2, 2> = Array::default();
    /// assert!(z.iter().all(|&x| x == 0.0));
    /// ```
    fn default() -> Self {
        Self::from_fn(|_, _| T::default())
    }
}

impl<T, const N: usize> Array<T, 1, N> {
    /// Builds a vector (a `1 × N` array) from a fixed-size array. This is the
    /// glyph strand `1 2 3`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let v = Array::vector([1, 2, 3]);
    /// assert_eq!(v.shape(), (1, 3));
    /// ```
    pub fn vector(items: [T; N]) -> Self {
        Self { data: items.into() }
    }
}

impl<T> Array<T, 1, 1> {
    /// Unwraps a `1 × 1` array, such as the result of reducing a vector,
    /// into its single element.
    ///
    /// ```
    /// use arrayglyph::{op::Add, Array};
    /// let total: i32 = Array::vector([1, 2, 3]).reduce_axis::<1>(Add).item();
    /// assert_eq!(total, 6);
    /// ```
    pub fn item(self) -> T {
        self.data
            .into_iter()
            .next()
            .expect("1x1 array has one element")
    }
}

impl<T, const ROWS: usize, const COLS: usize> Index<(usize, usize)> for Array<T, ROWS, COLS> {
    type Output = T;

    /// Indexes with `(row, col)`. Panics if either index is out of bounds.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 2], [3, 4]]);
    /// assert_eq!(m[(1, 0)], 3);
    /// ```
    fn index(&self, (r, c): (usize, usize)) -> &T {
        self.get(r, c)
            .unwrap_or_else(|| panic!("index ({r}, {c}) out of bounds for shape {ROWS}×{COLS}"))
    }
}

impl<T, const ROWS: usize, const COLS: usize> IndexMut<(usize, usize)> for Array<T, ROWS, COLS> {
    /// Mutably indexes with `(row, col)`.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut m = Array::from_rows([[1, 2], [3, 4]]);
    /// m[(0, 0)] = 9;
    /// assert_eq!(m.row(0), &[9, 2]);
    /// ```
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        self.get_mut(r, c)
            .unwrap_or_else(|| panic!("index ({r}, {c}) out of bounds for shape {ROWS}×{COLS}"))
    }
}

impl<T, const N: usize> Index<usize> for Array<T, 1, N> {
    type Output = T;

    /// Indexes a vector with a single index.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!(Array::vector([10, 20, 30])[1], 20);
    /// ```
    fn index(&self, i: usize) -> &T {
        &self.data[i]
    }
}

impl<T, const N: usize> IndexMut<usize> for Array<T, 1, N> {
    /// Mutably indexes a vector with a single index.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let mut v = Array::vector([10, 20, 30]);
    /// v[1] = 0;
    /// assert_eq!(v.as_slice(), &[10, 0, 30]);
    /// ```
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.data[i]
    }
}

impl<T, const ROWS: usize, const COLS: usize> IntoIterator for Array<T, ROWS, COLS> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    /// Consumes the array and yields its elements in row-major order.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let v: Vec<i32> = Array::vector([1, 2]).into_iter().collect();
    /// assert_eq!(v, vec![1, 2]);
    /// ```
    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

impl<'a, T, const ROWS: usize, const COLS: usize> IntoIterator for &'a Array<T, ROWS, COLS> {
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    /// Yields references to the elements in row-major order.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::vector([1, 2]);
    /// let mut n = 0;
    /// for x in &m { n += x; }
    /// assert_eq!(n, 3);
    /// ```
    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

macro_rules! impl_binop {
    ($trait:ident, $method:ident, $sym:literal) => {
        #[doc = concat!("Elementwise `", $sym, "` on two owned arrays of the same shape.")]
        ///
        /// ```
        /// use arrayglyph::Array;
        /// let a = Array::vector([8, 6]);
        /// let b = Array::vector([2, 3]);
        #[doc = concat!("let c = a ", $sym, " b;")]
        /// assert_eq!(c.len(), 2);
        /// ```
        impl<T, const ROWS: usize, const COLS: usize> core::ops::$trait for Array<T, ROWS, COLS>
        where
            T: core::ops::$trait<Output = T>,
        {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                Self {
                    data: self
                        .data
                        .into_iter()
                        .zip(rhs.data)
                        .map(|(a, b)| core::ops::$trait::$method(a, b))
                        .collect(),
                }
            }
        }

        #[doc = concat!("Elementwise `", $sym, "` on two borrowed arrays of the same shape.")]
        ///
        /// ```
        /// use arrayglyph::Array;
        /// let a = Array::vector([8, 6]);
        /// let b = Array::vector([2, 3]);
        #[doc = concat!("let c = &a ", $sym, " &b;")]
        /// assert_eq!(c.len(), 2);
        /// ```
        impl<T, const ROWS: usize, const COLS: usize> core::ops::$trait for &Array<T, ROWS, COLS>
        where
            T: Clone + core::ops::$trait<Output = T>,
        {
            type Output = Array<T, ROWS, COLS>;
            fn $method(self, rhs: Self) -> Array<T, ROWS, COLS> {
                Array {
                    data: self
                        .data
                        .iter()
                        .zip(&rhs.data)
                        .map(|(a, b)| core::ops::$trait::$method(a.clone(), b.clone()))
                        .collect(),
                }
            }
        }

        #[doc = concat!("Elementwise `", $sym, "` on an owned array and a borrowed one.")]
        ///
        /// ```
        /// use arrayglyph::Array;
        /// let a = Array::vector([8, 6]);
        /// let b = Array::vector([2, 3]);
        #[doc = concat!("let c = a ", $sym, " &b;")]
        /// assert_eq!(c.len(), 2);
        /// ```
        impl<T, const ROWS: usize, const COLS: usize> core::ops::$trait<&Array<T, ROWS, COLS>>
            for Array<T, ROWS, COLS>
        where
            T: Clone + core::ops::$trait<Output = T>,
        {
            type Output = Self;
            fn $method(self, rhs: &Self) -> Self {
                Self {
                    data: self
                        .data
                        .into_iter()
                        .zip(&rhs.data)
                        .map(|(a, b)| core::ops::$trait::$method(a, b.clone()))
                        .collect(),
                }
            }
        }

        #[doc = concat!("Elementwise `", $sym, "` on a borrowed array and an owned one.")]
        ///
        /// ```
        /// use arrayglyph::Array;
        /// let a = Array::vector([8, 6]);
        /// let b = Array::vector([2, 3]);
        #[doc = concat!("let c = &a ", $sym, " b;")]
        /// assert_eq!(c.len(), 2);
        /// ```
        impl<T, const ROWS: usize, const COLS: usize> core::ops::$trait<Array<T, ROWS, COLS>>
            for &Array<T, ROWS, COLS>
        where
            T: Clone + core::ops::$trait<Output = T>,
        {
            type Output = Array<T, ROWS, COLS>;
            fn $method(self, rhs: Array<T, ROWS, COLS>) -> Array<T, ROWS, COLS> {
                Array {
                    data: self
                        .data
                        .iter()
                        .zip(rhs.data)
                        .map(|(a, b)| core::ops::$trait::$method(a.clone(), b))
                        .collect(),
                }
            }
        }
    };
}

impl_binop!(Add, add, "+");
impl_binop!(Sub, sub, "-");
impl_binop!(Mul, mul, "*");
impl_binop!(Div, div, "/");
impl_binop!(Rem, rem, "%");

/// Elementwise operators with a scalar on the right: `&m * 2.0`, `m - 1`.
/// This is APL scalar extension without spelling out `Array::splat`.
/// Implemented for the primitive number types. Because several element
/// types qualify, an array of unsuffixed literals may need its element type
/// spelled out once (`1.0_f64`).
///
/// ```
/// use arrayglyph::Array;
/// let m = Array::from_rows([[1.0_f64, 2.0], [3.0, 4.0]]);
/// assert_eq!((&m * 2.0).as_slice(), &[2.0, 4.0, 6.0, 8.0]);
/// assert_eq!((&m - 1.0).as_slice(), &[0.0, 1.0, 2.0, 3.0]);
/// assert_eq!((m / 2.0).as_slice(), &[0.5, 1.0, 1.5, 2.0]);
/// assert_eq!((Array::vector([1_i32, 2]) + 10).as_slice(), &[11, 12]);
/// assert_eq!((Array::vector([7_i32, 9]) % 4).as_slice(), &[3, 1]);
/// ```
macro_rules! impl_scalar_ops {
    ($($t:ty),*) => {$(
        impl_scalar_ops!(@op $t, Add, add);
        impl_scalar_ops!(@op $t, Sub, sub);
        impl_scalar_ops!(@op $t, Mul, mul);
        impl_scalar_ops!(@op $t, Div, div);
        impl_scalar_ops!(@op $t, Rem, rem);
    )*};
    (@op $t:ty, $trait:ident, $method:ident) => {
        impl<const ROWS: usize, const COLS: usize> core::ops::$trait<$t> for Array<$t, ROWS, COLS> {
            type Output = Self;
            fn $method(self, rhs: $t) -> Self {
                self.map(|x| core::ops::$trait::$method(x, rhs))
            }
        }
        impl<const ROWS: usize, const COLS: usize> core::ops::$trait<$t> for &Array<$t, ROWS, COLS> {
            type Output = Array<$t, ROWS, COLS>;
            fn $method(self, rhs: $t) -> Array<$t, ROWS, COLS> {
                Array {
                    data: self
                        .data
                        .iter()
                        .map(|&x| core::ops::$trait::$method(x, rhs))
                        .collect(),
                }
            }
        }
    };
}

impl_scalar_ops!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

impl<T: core::ops::Neg<Output = T>, const ROWS: usize, const COLS: usize> core::ops::Neg
    for Array<T, ROWS, COLS>
{
    type Output = Self;

    /// Elementwise negation (APL monadic `-`).
    ///
    /// ```
    /// use arrayglyph::Array;
    /// assert_eq!((-Array::vector([1, -2])).as_slice(), &[-1, 2]);
    /// ```
    fn neg(self) -> Self {
        self.map(|x| -x)
    }
}

impl<T, const ROWS: usize, const COLS: usize> core::ops::Neg for &Array<T, ROWS, COLS>
where
    T: Clone + core::ops::Neg<Output = T>,
{
    type Output = Array<T, ROWS, COLS>;

    /// Elementwise negation that keeps the operand.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let a = Array::vector([1, -2]);
    /// assert_eq!((-&a).as_slice(), &[-1, 2]);
    /// assert_eq!(a.as_slice(), &[1, -2]);
    /// ```
    fn neg(self) -> Array<T, ROWS, COLS> {
        Array {
            data: self.data.iter().map(|x| -x.clone()).collect(),
        }
    }
}

impl<T: fmt::Debug, const ROWS: usize, const COLS: usize> fmt::Debug for Array<T, ROWS, COLS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Array<{ROWS}×{COLS}>")?;
        f.debug_list().entries(self.rows()).finish()
    }
}

impl<T: fmt::Display, const ROWS: usize, const COLS: usize> fmt::Display for Array<T, ROWS, COLS> {
    /// Prints APL-style: right-aligned columns, one line per row.
    ///
    /// A precision (`{:.2}`) is applied to every element, which keeps
    /// floating-point tables readable, and a width (`{:6}`) sets the minimum
    /// column width.
    ///
    /// ```
    /// use arrayglyph::Array;
    /// let m = Array::from_rows([[1, 20], [300, 4]]);
    /// assert_eq!(m.to_string(), "  1 20\n300  4");
    ///
    /// let t = Array::from_rows([[1.0, 2.25], [-0.5, 10.0]]);
    /// assert_eq!(format!("{t:.1}"), " 1.0  2.2\n-0.5 10.0");
    /// assert_eq!(format!("{:4}", Array::vector([1, 2])), "   1    2");
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cells: Vec<String> = match f.precision() {
            Some(p) => self.data.iter().map(|x| format!("{x:.p$}")).collect(),
            None => self.data.iter().map(ToString::to_string).collect(),
        };
        let min_width = f.width().unwrap_or(0);
        let widths: Vec<usize> = (0..COLS)
            .map(|c| {
                (0..ROWS)
                    .map(|r| cells[r * COLS + c].chars().count())
                    .max()
                    .unwrap_or(0)
                    .max(min_width)
            })
            .collect();
        for r in 0..ROWS {
            if r > 0 {
                writeln!(f)?;
            }
            for c in 0..COLS {
                if c > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:>w$}", cells[r * COLS + c], w = widths[c])?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod transpose_tests {
    use crate::Array;

    fn check<const R: usize, const C: usize>() {
        let a = Array::<usize, R, C>::from_fn(|r, c| r * 1000 + c);
        let t = a.transpose();
        for r in 0..R {
            for c in 0..C {
                assert_eq!(t.row(c)[r], r * 1000 + c, "{R}x{C} at {r},{c}");
            }
        }
        assert_eq!(t.transpose(), a);
    }

    #[test]
    fn transpose_matches_the_definition_for_blocks_and_edges() {
        check::<0, 5>();
        check::<5, 0>();
        check::<1, 100>();
        check::<100, 1>();
        check::<8, 8>();
        check::<9, 7>();
        check::<31, 33>();
        check::<32, 32>();
        check::<33, 65>();
        check::<70, 3>();
        check::<3, 70>();
    }

    #[test]
    fn reduce_down_columns_folds_from_the_top_for_odd_and_even_rows() {
        fn check<const R: usize, const C: usize>() {
            let a = Array::<i64, R, C>::from_fn(|r, c| {
                (r * 7 + c * 3) as i64 * if r % 3 == 0 { -1 } else { 1 }
            });
            let got = a.reduce(crate::op::Sub);
            for c in 0..C {
                let want = (1..R).fold(a.row(0)[c], |acc, r| acc - a.row(r)[c]);
                assert_eq!(got.row(0)[c], want, "{R}x{C} column {c}");
            }
        }
        check::<2, 3>();
        check::<3, 3>();
        check::<4, 1>();
        check::<5, 4>();
        check::<6, 0>();
        check::<101, 10>();
    }

    #[test]
    fn transpose_clones_elements_that_are_not_copy() {
        let a = Array::<String, 40, 35>::from_fn(|r, c| format!("{r}/{c}"));
        let t = a.transpose();
        assert_eq!(t.row(34)[39], "39/34");
        assert_eq!(t.transpose(), a);
    }
}

#[cfg(test)]
mod scan_tests {
    use crate::Array;
    use crate::op::{Max, Sub};

    fn left_fold_columns<const R: usize, const C: usize>(a: &Array<i64, R, C>) -> Vec<i64> {
        let mut want = Vec::with_capacity(R * C);
        for c in 0..C {
            let mut acc = a.row(0)[c];
            want.push(acc);
            for r in 1..R {
                acc -= a.row(r)[c];
                want.push(acc);
            }
        }
        // want is column-major; put it back in row-major order.
        let mut row_major = vec![0; R * C];
        for c in 0..C {
            for r in 0..R {
                row_major[r * C + c] = want[c * R + r];
            }
        }
        row_major
    }

    fn left_fold_rows<const R: usize, const C: usize>(a: &Array<i64, R, C>) -> Vec<i64> {
        let mut want = Vec::with_capacity(R * C);
        for r in 0..R {
            let mut acc = a.row(r)[0];
            want.push(acc);
            for c in 1..C {
                acc -= a.row(r)[c];
                want.push(acc);
            }
        }
        want
    }

    fn check<const R: usize, const C: usize>() {
        let a = Array::<i64, R, C>::from_fn(|r, c| {
            (r * 7 + c * 3) as i64 * if (r + c) % 3 == 0 { -1 } else { 1 }
        });
        assert_eq!(
            a.scan_axis::<0>(Sub).as_slice(),
            left_fold_columns(&a).as_slice(),
            "axis 0 {R}x{C}"
        );
        assert_eq!(
            a.scan_axis::<1>(Sub).as_slice(),
            left_fold_rows(&a).as_slice(),
            "axis 1 {R}x{C}"
        );
    }

    #[test]
    fn scans_are_left_folds_on_both_axes() {
        check::<2, 2>();
        check::<2, 5>();
        check::<3, 2>();
        check::<5, 4>();
        check::<7, 3>();
        check::<11, 11>();
        check::<20, 8>();
        check::<8, 20>();
        check::<101, 2>();
        // Shapes on each side of the axis-1 cutoff for wide arrays just
        // over 100 elements.
        check::<6, 17>();
        check::<6, 19>();
        check::<6, 20>();
        check::<7, 16>();
        check::<8, 13>();
        check::<8, 14>();
        check::<9, 12>();
        check::<9, 13>();
    }

    #[test]
    fn scans_keep_a_length_one_axis_that_is_not_scanned() {
        let one_col = Array::<i64, 4, 1>::from_fn(|r, _| (r as i64) * 3 - 4);
        assert_eq!(
            one_col.scan_axis::<0>(Sub).as_slice(),
            left_fold_columns(&one_col).as_slice()
        );
        let one_row = Array::<i64, 1, 6>::from_fn(|_, c| (c as i64) * 2 - 5);
        assert_eq!(
            one_row.scan_axis::<1>(Sub).as_slice(),
            left_fold_rows(&one_row).as_slice()
        );
        let no_rows = Array::<i64, 0, 3>::from_fn(|_, _| 1);
        assert_eq!(no_rows.scan_axis::<1>(Sub).shape(), (0, 3));
    }

    #[test]
    fn column_scan_allows_zero_columns() {
        let a = Array::<i64, 3, 0>::from_fn(|_, _| 0);
        assert_eq!(a.scan_axis::<0>(Sub).shape(), (3, 0));
    }

    #[test]
    fn scan_clones_elements_that_are_not_copy() {
        let a = Array::<String, 3, 3>::from_fn(|r, c| format!("{}", (r * 3 + c) % 5));
        let down = a.scan_axis::<0>(Max);
        let along = a.scan_axis::<1>(Max);
        assert_eq!(down.row(2)[0], "3");
        assert_eq!(along.row(0)[2], "2");
        assert_eq!(a.row(0)[0], "0");
    }
}

#[cfg(test)]
mod scalar_op_tests {
    use crate::Array;

    #[test]
    fn borrowed_scalar_ops_match_owned_and_keep_operand() {
        let a = Array::from_rows([[10_i32, 20], [30, 40]]);
        assert_eq!((&a + 5).as_slice(), (a.clone() + 5).as_slice());
        assert_eq!((&a - 3).as_slice(), (a.clone() - 3).as_slice());
        assert_eq!((&a * 2).as_slice(), (a.clone() * 2).as_slice());
        assert_eq!((&a / 5).as_slice(), (a.clone() / 5).as_slice());
        assert_eq!((&a % 7).as_slice(), (a.clone() % 7).as_slice());
        assert_eq!(a.as_slice(), &[10, 20, 30, 40]);

        let empty = Array::<f64, 0, 4>::from_vec(vec![]).unwrap();
        assert_eq!((&empty * 2.0).shape(), (0, 4));
    }
}

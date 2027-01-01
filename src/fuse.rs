//! One-loop evaluation for [`ag!`](crate::ag).
//!
//! Nothing here is meant to be named by a user; it is public only because
//! the macro's expansion is compiled in the caller's crate.
//!
//! Inside `+#( … )` the macro wraps each operand in a `Probe`. An array of
//! a concrete shape becomes a `Lazy` leaf; anything else comes back
//! unchanged and behaves as it always did. Rust's own operators then build a
//! small expression tree out of the leaves, in Rust's order of precedence,
//! and the reduction walks it row by row without building the `R × C`
//! arrays in between. When the whole `ag!` call is such an expression, its
//! result is filled by one loop in the same way.

use core::borrow::Borrow;
use core::marker::PhantomData;

use crate::op::{Add, Div, Dyadic, Max, Min, Mul, Sub};
use crate::{Array, Axis};

/// Returns `a`. It gives an operand's block the form of a call.
#[inline(always)]
pub fn operand<A>(a: A) -> A {
    a
}

/// An operand whose kind is still to be found.
pub struct Probe<A>(pub A);

/// The answer for an owned array: move it into a leaf.
pub struct IsArray;

/// The answer for a borrowed array: wrap the borrow.
pub struct IsRef;

/// The answer for everything else: leave it alone.
pub struct IsPlain;

// Inherent methods win over trait methods, so an array finds its own answer
// and every other type falls through to `PlainKind`.
//
// `T: Clone` is part of the question: owned arrays of a type that cannot be
// cloned still have operators, and keep them.
impl<T: Clone, const R: usize, const C: usize> Probe<Array<T, R, C>> {
    /// An owned array.
    pub fn kind(&self) -> IsArray {
        IsArray
    }
}

impl<T: Clone, const R: usize, const C: usize> Probe<&Array<T, R, C>> {
    /// A borrowed array.
    pub fn kind(&self) -> IsRef {
        IsRef
    }
}

/// The fallback for operands that are not arrays.
pub trait PlainKind {
    /// Not an array.
    fn kind(&self) -> IsPlain {
        IsPlain
    }
}

impl<A> PlainKind for Probe<A> {}

impl IsPlain {
    /// Returns the operand as it was.
    pub fn lift<A>(self, a: A) -> A {
        a
    }
}

impl IsArray {
    /// Turns an owned array into a leaf. It is moved here, as the operator it
    /// stands beside would have moved it.
    pub fn lift<T, const R: usize, const C: usize>(
        self,
        a: Array<T, R, C>,
    ) -> Lazy<Leaf<Array<T, R, C>, R, C>, T, R, C> {
        Lazy::new(Leaf(a))
    }
}

impl IsRef {
    /// Turns a borrowed array into a leaf.
    pub fn lift<T, const R: usize, const C: usize>(
        self,
        a: &Array<T, R, C>,
    ) -> Lazy<Leaf<&Array<T, R, C>, R, C>, T, R, C> {
        Lazy::new(Leaf(a))
    }
}

/// A borrow of an operand, to ask whether it is an array before it is used.
///
/// A whole `ag!` call is evaluated if any operand is. Its value is not asked,
/// because Rust may not know that type yet: in `x * x - 1` the elements can
/// still be of any integer type.
pub struct Seen<A>(pub A);

impl<T: Clone, const R: usize, const C: usize> Seen<&Array<T, R, C>> {
    /// An owned array.
    pub fn or<K>(&self, _: K) -> HasArray {
        HasArray
    }
}

impl<T: Clone, const R: usize, const C: usize> Seen<&&Array<T, R, C>> {
    /// A borrowed array.
    pub fn or<K>(&self, _: K) -> HasArray {
        HasArray
    }
}

/// The fallback for operands that are not arrays.
pub trait SeenPlain {
    /// The answer of the operands before this one.
    fn or<K>(&self, before: K) -> K {
        before
    }
}

impl<A> SeenPlain for Seen<A> {}

/// The answer for operands with an array among them.
pub struct HasArray;

/// The answer for operands without one.
pub struct NoArray;

impl HasArray {
    /// Evaluates the expression.
    pub fn eval<E: Evaluate>(self, e: E) -> E::Value {
        e.evaluate()
    }
}

impl NoArray {
    /// Returns the value as it is.
    pub fn eval<A>(self, a: A) -> A {
        a
    }
}

/// An expression that can be evaluated.
pub trait Evaluate {
    /// The array it makes.
    type Value;
    /// Computes every element in one loop. The result takes over the storage
    /// of an owned leftmost operand, or is one new array.
    fn evaluate(self) -> Self::Value;
}

impl<N: Node<T>, T, const R: usize, const C: usize> Evaluate for Lazy<N, T, R, C> {
    type Value = Array<T, R, C>;
    fn evaluate(self) -> Array<T, R, C> {
        array(self.node.into_all().collect())
    }
}

/// A node of an expression: it can produce any one row of its value, each row
/// in turn, or all of it.
pub trait Node<T> {
    /// The elements of row `r`, left to right.
    fn row<'a>(&'a self, r: usize) -> impl Iterator<Item = T>
    where
        T: 'a;

    /// Each row from the top down, for `C >= 1`. A row found by its number
    /// costs a bounds check in every leaf, and that adds up when the rows are
    /// short.
    fn rows<'a>(&'a self) -> impl Iterator<Item = impl Iterator<Item = T>>
    where
        T: 'a;

    /// Every element, row by row. One run over the whole storage is a longer
    /// loop than a run per row, which counts when the rows are short. It takes
    /// the node so that `collect` can write over the storage of an owned
    /// leftmost leaf, as the operators do.
    fn into_all(self) -> impl Iterator<Item = T>;
}

/// An array, owned (`A = Array`) or borrowed (`A = &Array`).
pub struct Leaf<A, const R: usize, const C: usize>(A);

impl<A, T: Clone, const R: usize, const C: usize> Node<T> for Leaf<A, R, C>
where
    A: Borrow<Array<T, R, C>> + IntoElements<T>,
{
    #[inline]
    fn row<'a>(&'a self, r: usize) -> impl Iterator<Item = T>
    where
        T: 'a,
    {
        self.0.borrow().as_slice()[r * C..][..C].iter().cloned()
    }

    #[inline]
    fn rows<'a>(&'a self) -> impl Iterator<Item = impl Iterator<Item = T>>
    where
        T: 'a,
    {
        let rows = self.0.borrow().as_slice().chunks_exact(C);
        rows.map(|row| row.iter().cloned())
    }

    #[inline]
    fn into_all(self) -> impl Iterator<Item = T> {
        self.0.into_elements()
    }
}

/// What a leaf holds: an array or a borrow of one.
pub trait IntoElements<T> {
    /// The elements, moved out of an owned array and cloned from a borrowed one.
    fn into_elements(self) -> impl Iterator<Item = T>;
}

impl<T, const R: usize, const C: usize> IntoElements<T> for Array<T, R, C> {
    #[inline]
    fn into_elements(self) -> impl Iterator<Item = T> {
        self.into_iter()
    }
}

impl<T: Clone, const R: usize, const C: usize> IntoElements<T> for &Array<T, R, C> {
    #[inline]
    fn into_elements(self) -> impl Iterator<Item = T> {
        self.iter().cloned()
    }
}

/// `left op right`, element by element.
pub struct Zip<L, Rhs, O>(L, Rhs, PhantomData<O>);

impl<T, L: Node<T>, Rhs: Node<T>, O: Apply<T>> Node<T> for Zip<L, Rhs, O> {
    #[inline]
    fn row<'a>(&'a self, r: usize) -> impl Iterator<Item = T>
    where
        T: 'a,
    {
        self.0
            .row(r)
            .zip(self.1.row(r))
            .map(|(a, b)| O::apply(a, b))
    }

    #[inline]
    fn rows<'a>(&'a self) -> impl Iterator<Item = impl Iterator<Item = T>>
    where
        T: 'a,
    {
        let rows = self.0.rows().zip(self.1.rows());
        rows.map(|(left, right)| left.zip(right).map(|(a, b)| O::apply(a, b)))
    }

    #[inline]
    fn into_all(self) -> impl Iterator<Item = T> {
        self.0
            .into_all()
            .zip(self.1.into_all())
            .map(|(a, b)| O::apply(a, b))
    }
}

/// `left op scalar`.
pub struct WithScalar<L, T, O>(L, T, PhantomData<O>);

impl<T: Clone, L: Node<T>, O: Apply<T>> Node<T> for WithScalar<L, T, O> {
    #[inline]
    fn row<'a>(&'a self, r: usize) -> impl Iterator<Item = T>
    where
        T: 'a,
    {
        self.0.row(r).map(|a| O::apply(a, self.1.clone()))
    }

    #[inline]
    fn rows<'a>(&'a self) -> impl Iterator<Item = impl Iterator<Item = T>>
    where
        T: 'a,
    {
        let rows = self.0.rows();
        rows.map(|row| row.map(|a| O::apply(a, self.1.clone())))
    }

    #[inline]
    fn into_all(self) -> impl Iterator<Item = T> {
        self.0.into_all().map(move |a| O::apply(a, self.1.clone()))
    }
}

/// Unary minus.
pub struct Negate<N>(N);

impl<T: core::ops::Neg<Output = T>, N: Node<T>> Node<T> for Negate<N> {
    #[inline]
    fn row<'a>(&'a self, r: usize) -> impl Iterator<Item = T>
    where
        T: 'a,
    {
        self.0.row(r).map(|a| -a)
    }

    #[inline]
    fn rows<'a>(&'a self) -> impl Iterator<Item = impl Iterator<Item = T>>
    where
        T: 'a,
    {
        self.0.rows().map(|row| row.map(|a| -a))
    }

    #[inline]
    fn into_all(self) -> impl Iterator<Item = T> {
        self.0.into_all().map(|a| -a)
    }
}

/// An elementwise operator.
pub trait Apply<T> {
    /// `a op b`.
    fn apply(a: T, b: T) -> T;
}

macro_rules! arithmetic {
    ($($marker:ident)*) => {$(
        impl<T> Apply<T> for $marker
        where
            $marker: Dyadic<T>,
        {
            #[inline]
            fn apply(a: T, b: T) -> T {
                <$marker as Dyadic<T>>::apply(a, b)
            }
        }
    )*};
}

arithmetic!(Add Sub Mul Div);

/// `%`, which has no glyph and so no public marker.
pub struct Rem;

impl<T: core::ops::Rem<Output = T>> Apply<T> for Rem {
    #[inline]
    fn apply(a: T, b: T) -> T {
        a % b
    }
}

/// A shape, as a type, so that a mismatch can be named in an error.
pub struct Shape<const R: usize, const C: usize>;

/// Implemented only when two shapes are the same.
#[diagnostic::on_unimplemented(
    message = "ag!: shape mismatch: `{Self}` against `{Other}`",
    label = "the two sides of this operator have different shapes",
    note = "`Shape<rows, columns>`; elementwise operators need the same shape on both sides"
)]
pub trait SameShape<Other> {}

impl<S> SameShape<S> for S {}

/// An elementwise expression of shape `R × C` that has not been evaluated.
///
/// It has the reduction and scan methods of [`Array`], with the same names,
/// so the macro writes the same call whether or not an operand was wrapped.
pub struct Lazy<N, T, const R: usize, const C: usize> {
    node: N,
    element: PhantomData<T>,
}

impl<N, T, const R: usize, const C: usize> Lazy<N, T, R, C> {
    fn new(node: N) -> Self {
        Self {
            node,
            element: PhantomData,
        }
    }
}

macro_rules! operator {
    ($trait:ident, $method:ident, $marker:ty) => {
        impl<N, M, T, const R: usize, const C: usize, const R2: usize, const C2: usize>
            core::ops::$trait<Lazy<M, T, R2, C2>> for Lazy<N, T, R, C>
        where
            N: Node<T>,
            M: Node<T>,
            T: core::ops::$trait<Output = T>,
            Shape<R, C>: SameShape<Shape<R2, C2>>,
        {
            type Output = Lazy<Zip<N, M, $marker>, T, R, C>;
            #[inline]
            fn $method(self, rhs: Lazy<M, T, R2, C2>) -> Self::Output {
                Lazy::new(Zip(self.node, rhs.node, PhantomData))
            }
        }

        operator!(@scalar $trait, $method, $marker,
            i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64);
    };
    (@scalar $trait:ident, $method:ident, $marker:ty, $($t:ty)*) => {$(
        impl<N: Node<$t>, const R: usize, const C: usize> core::ops::$trait<$t>
            for Lazy<N, $t, R, C>
        {
            type Output = Lazy<WithScalar<N, $t, $marker>, $t, R, C>;
            #[inline]
            fn $method(self, rhs: $t) -> Self::Output {
                Lazy::new(WithScalar(self.node, rhs, PhantomData))
            }
        }
    )*};
}

operator!(Add, add, Add);
operator!(Sub, sub, Sub);
operator!(Mul, mul, Mul);
operator!(Div, div, Div);
operator!(Rem, rem, Rem);

impl<N, T, const R: usize, const C: usize> core::ops::Neg for Lazy<N, T, R, C>
where
    N: Node<T>,
    T: core::ops::Neg<Output = T>,
{
    type Output = Lazy<Negate<N>, T, R, C>;
    #[inline]
    fn neg(self) -> Self::Output {
        Lazy::new(Negate(self.node))
    }
}

/// The two ways to fold or scan an `R × C` expression.
pub trait LazyAxis<const R: usize, const C: usize> {
    /// The shape left after folding this axis away.
    type Reduced<T>;
    /// A left fold along this axis.
    fn reduce<T: Clone, O: Dyadic<T>>(node: &impl Node<T>) -> Self::Reduced<T>;
    /// Every step of that fold.
    fn scan<T: Clone, O: Dyadic<T>>(node: impl Node<T>) -> Array<T, R, C>;
}

fn array<T, const R: usize, const C: usize>(data: Vec<T>) -> Array<T, R, C> {
    match Array::from_vec(data) {
        Ok(a) => a,
        Err(e) => unreachable!("a node yields R rows of C elements: {e}"),
    }
}

impl<const R: usize, const C: usize> LazyAxis<R, C> for Axis<0> {
    type Reduced<T> = Array<T, 1, C>;

    fn reduce<T: Clone, O: Dyadic<T>>(node: &impl Node<T>) -> Array<T, 1, C> {
        const {
            assert!(
                R >= 2,
                "reduce along axis 0 needs at least 2 rows: a 1-row array (such as a \
                 vector) is unchanged by it; use axis 1, e.g. `reduce!(+[1], v)` or `v.sum::<1>()`"
            )
        };
        if C == 0 {
            return array(Vec::new());
        }
        // One accumulator per column. Two rows go in per pass, which halves
        // the loads and stores of the accumulators; each column still folds
        // from the top down.
        let mut rows = node.rows();
        let mut acc: Vec<T> = rows.next().expect("R >= 2").collect();
        while let Some(row) = rows.next() {
            if let Some(next) = rows.next() {
                for ((a, x), y) in acc.iter_mut().zip(row).zip(next) {
                    *a = O::apply(O::apply(a.clone(), x), y);
                }
            } else {
                for (a, x) in acc.iter_mut().zip(row) {
                    *a = O::apply(a.clone(), x);
                }
            }
        }
        array(acc)
    }

    fn scan<T: Clone, O: Dyadic<T>>(node: impl Node<T>) -> Array<T, R, C> {
        const {
            assert!(
                R >= 2,
                "scan along axis 0 needs at least 2 rows: a 1-row array (such as a \
                 vector) is unchanged by it; use axis 1, e.g. `reduce!(+[1], v)` or `v.sum::<1>()`"
            )
        };
        // The result is filled with the elements and then folded in place.
        let mut data = node.into_all().collect::<Vec<T>>();
        if R == 2 && C < 16 {
            // Narrow two-row arrays are slower with exact row slices.
            for r in 1..R {
                let (above, below) = data.split_at_mut(r * C);
                for (x, prev) in below.iter_mut().zip(&above[(r - 1) * C..]) {
                    *x = O::apply(prev.clone(), x.clone());
                }
            }
        } else {
            for r in 1..R {
                let (above, below) = data.split_at_mut(r * C);
                // Exact rows give both iterators the same length, as in
                // Array::scan.
                let prev = &above[(r - 1) * C..r * C];
                for (x, prev) in below[..C].iter_mut().zip(prev) {
                    *x = O::apply(prev.clone(), x.clone());
                }
            }
        }
        array(data)
    }
}

impl<const R: usize, const C: usize> LazyAxis<R, C> for Axis<1> {
    type Reduced<T> = Array<T, R, 1>;

    fn reduce<T: Clone, O: Dyadic<T>>(node: &impl Node<T>) -> Array<T, R, 1> {
        const {
            assert!(
                C >= 2,
                "reduce along axis 1 needs at least 2 columns: a 1-column array is \
                 unchanged by it; use axis 0, e.g. `reduce!(+[0], m)` or `m.sum::<0>()`"
            )
        };
        let data = (0..R)
            .map(|r| node.row(r).reduce(O::apply).expect("C >= 2"))
            .collect();
        array(data)
    }

    fn scan<T: Clone, O: Dyadic<T>>(node: impl Node<T>) -> Array<T, R, C> {
        const {
            assert!(
                C >= 2,
                "scan along axis 1 needs at least 2 columns: a 1-column array is \
                 unchanged by it; use axis 0, e.g. `reduce!(+[0], m)` or `m.sum::<0>()`"
            )
        };
        let mut data = node.into_all().collect::<Vec<T>>();
        for row in data.chunks_exact_mut(C) {
            for i in 1..C {
                row[i] = O::apply(row[i - 1].clone(), row[i].clone());
            }
        }
        array(data)
    }
}

macro_rules! named {
    ($($reduce:ident $scan:ident $op:ident: $($bound:path),+;)*) => {$(
        impl<N: Node<T>, T: Clone $(+ $bound)+, const R: usize, const C: usize> Lazy<N, T, R, C> {
            /// The reduction of the same name on [`Array`].
            pub fn $reduce<const AXIS: usize>(&self) -> <Axis<AXIS> as LazyAxis<R, C>>::Reduced<T>
            where
                Axis<AXIS>: LazyAxis<R, C>,
            {
                <Axis<AXIS> as LazyAxis<R, C>>::reduce::<T, $op>(&self.node)
            }

            /// The scan of the same name on [`Array`].
            pub fn $scan<const AXIS: usize>(self) -> Array<T, R, C>
            where
                Axis<AXIS>: LazyAxis<R, C>,
            {
                <Axis<AXIS> as LazyAxis<R, C>>::scan::<T, $op>(self.node)
            }
        }
    )*};
}

named! {
    sum cumsum Add: core::ops::Add<Output = T>;
    prod cumprod Mul: core::ops::Mul<Output = T>;
    max cummax Max: PartialOrd;
    min cummin Min: PartialOrd;
}

impl<N: Node<T>, T: Clone, const R: usize, const C: usize> Lazy<N, T, R, C> {
    /// [`Array::reduce_axis`].
    pub fn reduce_axis<const AXIS: usize>(
        &self,
        _op: impl Dyadic<T>,
    ) -> <Axis<AXIS> as LazyAxis<R, C>>::Reduced<T>
    where
        Axis<AXIS>: LazyAxis<R, C>,
    {
        self.reduce_with::<AXIS, _>(_op)
    }

    /// [`Array::scan_axis`].
    pub fn scan_axis<const AXIS: usize>(self, _op: impl Dyadic<T>) -> Array<T, R, C>
    where
        Axis<AXIS>: LazyAxis<R, C>,
    {
        self.scan_with::<AXIS, _>(_op)
    }

    fn reduce_with<const AXIS: usize, O: Dyadic<T>>(
        &self,
        _op: O,
    ) -> <Axis<AXIS> as LazyAxis<R, C>>::Reduced<T>
    where
        Axis<AXIS>: LazyAxis<R, C>,
    {
        <Axis<AXIS> as LazyAxis<R, C>>::reduce::<T, O>(&self.node)
    }

    fn scan_with<const AXIS: usize, O: Dyadic<T>>(self, _op: O) -> Array<T, R, C>
    where
        Axis<AXIS>: LazyAxis<R, C>,
    {
        <Axis<AXIS> as LazyAxis<R, C>>::scan::<T, O>(self.node)
    }
}

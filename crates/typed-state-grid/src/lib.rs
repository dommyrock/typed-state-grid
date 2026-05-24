//! Idiomatic typestate-encoded grid navigation.
//!
//! See the workspace `README.md` for the full design discussion and a
//! point-by-point comparison with the original `typed-grid-rs`.

use std::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

// ---------- Direction alphabet (sealed) ----------

pub trait Direction: sealed::Sealed {}

pub struct Left;
pub struct Right;
pub struct Up;
pub struct Down;

impl sealed::Sealed for Left {}
impl Direction for Left {}
impl sealed::Sealed for Right {}
impl Direction for Right {}
impl sealed::Sealed for Up {}
impl Direction for Up {}
impl sealed::Sealed for Down {}
impl Direction for Down {}

// ---------- Position: one generic, sealed type family ----------

pub struct Pos<const X: usize, const Y: usize>;

pub trait Position: sealed::Sealed {
    const X: usize;
    const Y: usize;
}

impl<const X: usize, const Y: usize> sealed::Sealed for Pos<X, Y> {}
impl<const X: usize, const Y: usize> Position for Pos<X, Y> {
    const X: usize = X;
    const Y: usize = Y;
}

// ---------- Observer: generic over the next position, no runtime sum type ----------

pub trait Observer {
    fn moved<P: Position>(&mut self);
}

impl Observer for () {
    fn moved<P: Position>(&mut self) {}
}

// ---------- The carrier: marker P lives only at the type level ----------

pub struct Grid<P: Position, T, const W: usize, const H: usize> {
    state: T,
    _p: PhantomData<P>,
}

impl<P: Position, T, const W: usize, const H: usize> Grid<P, T, W, H> {
    pub fn new(state: T) -> Self {
        Self {
            state,
            _p: PhantomData,
        }
    }
    pub fn state(&self) -> &T {
        &self.state
    }
    pub fn state_mut(&mut self) -> &mut T {
        &mut self.state
    }
    pub fn into_inner(self) -> T {
        self.state
    }
}

// ---------- The one transition trait (consuming-self) ----------

pub trait Step<D: Direction>: Sized {
    type Output;
    fn step(self) -> Self::Output;
}

// Re-export the macro so users only need `use typed_state_grid::*`.
pub use typed_state_grid_macro::grid;

// -----------------------------------------------------------------------------
// NOTE — once `#![feature(generic_const_exprs)]` stabilises, the proc macro can
// be deleted in favour of four blanket impls. Sketch:
//
//     impl<const X: usize, const Y: usize, const W: usize, const H: usize, T>
//         Step<Right> for Grid<Pos<X, Y>, T, W, H>
//     where
//         T: Observer,
//         [(); W - X - 1]: , // proves X + 1 < W at type-check time
//     {
//         type Output = Grid<Pos<{ X + 1 }, Y>, T, W, H>;
//         fn step(mut self) -> Self::Output {
//             self.state.moved::<Pos<{ X + 1 }, Y>>();
//             Grid::new(self.into_inner())
//         }
//     }
//
// Today (stable), we monomorphise the impls per (W, H) via `grid!` instead.
// -----------------------------------------------------------------------------

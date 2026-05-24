# typed-state-grid

**Idiomatic typestate-encoded grid navigation in Rust.**

A from-scratch redesign of [`typed-grid-rs`](https://github.com/tgrospic/typed-grid-rs)
(tgrospic) that swaps the original *type-indexed lattice* for a textbook
**typestate** machine — sealed states, const-generic positions, `PhantomData`
markers, and capability traits gating state-specific methods.

> Inspired by `typed-grid-rs`. This crate keeps the spirit (compile-time
> movement constraints on a 2-D grid) but follows the classical Rust typestate
> recipe end-to-end.

---

## Quick start

```rust
use typed_state_grid::{grid, Pos, Observer, Position};

grid!(3, 3); // generates Grid3x3<P, T> + Step impls + Corner/Edge/Interior

#[derive(Default)]
struct Trace { steps: usize }

impl Observer for Trace {
    fn moved<P: Position>(&mut self) {
        self.steps += 1;
        println!("→ ({}, {})", P::X, P::Y);
    }
}

let g: Grid3x3<Pos<0, 0>, Trace> = Grid3x3::new(Trace::default());
let g = g.right().right().down().down(); // ends at Pos<2, 2>
// g.right();  // compile error — no Step<Right> for Pos<2, _>

let corner: Grid3x3<Pos<0, 0>, ()> = Grid3x3::new(());
let _ = corner.rotate_view(); // only exists at corner cells

let interior: Grid3x3<Pos<1, 1>, ()> = Grid3x3::new(());
// interior.rotate_view();  // compile error — Pos<1,1>: Corner is not satisfied
```

Run the full demo:

```bash
cargo run -p samples
```

---

## Design — what changed vs. `typed-grid-rs`

The original is a brilliant compile-time-checked grid, but framed as a
type-indexed lattice rather than as a typestate machine. Six concrete changes
move it onto the canonical typestate path:

| # | Original (`typed-grid-rs`)                              | Here (`typed-state-grid`)                                                                   |
|---|---------------------------------------------------------|----------------------------------------------------------------------------------------------|
| 1 | Marker stored as a real field: `Ctx(P, T)`              | `Grid<P, T, W, H> { state: T, _p: PhantomData<P> }` — marker exists only at the type level   |
| 2 | One `pub struct PosXxY;` per cell, not sealed           | One generic `Pos<const X, const Y>`; `Position: sealed::Sealed` blocks downstream variants   |
| 3 | Four open traits (`MoveRight/Left/Up/Down`)             | One `Step<D: Direction>`; sealed `Direction = {Left, Right, Up, Down}`                       |
| 4 | Uniform API at every cell                               | Capability traits `Corner` / `Edge` / `Interior` gate state-specific methods (`rotate_view`) |
| 5 | Runtime `Position` enum allocated every step            | `Observer::moved<P: Position>(&mut self)` — generic, monomorphised, no sum type              |
| 6 | `W·H` distinct nominal types via macro                  | One generic `Pos<X, Y>` family; macro only emits *impls* (stable Rust limitation, see below) |

The mechanism (absent `impl` ⇒ compile error) is the same. The framing is what
flipped: from *"the position is an index"* to *"the value is in state P, and
the methods available depend on P."*

### The one stable-Rust concession

Today the proc macro still emits one `Step` impl per legal cell. That is
because stable Rust cannot express the bound `where X + 1 < W` on a const
generic. Once
[`generic_const_exprs`](https://github.com/rust-lang/rust/issues/76560)
stabilises, the macro disappears entirely:

```rust
// nightly-only sketch — currently lives as a comment in src/lib.rs:
impl<const X: usize, const Y: usize, const W: usize, const H: usize, T>
    Step<Right> for Grid<Pos<X, Y>, T, W, H>
where
    T: Observer,
    [(); W - X - 1]: , // type-level proof that X + 1 < W
{
    type Output = Grid<Pos<{ X + 1 }, Y>, T, W, H>;
    fn step(mut self) -> Self::Output {
        self.state.moved::<Pos<{ X + 1 }, Y>>();
        Grid::new(self.into_inner())
    }
}
```

Four such impls (one per direction) would replace the entire proc macro.

### Why a newtype per grid shape?

Rust's orphan rule forbids `impl ForeignTrait for ForeignType` outside the
defining crate. `grid!(3, 3)` lives in the *caller's* crate, so it cannot
write `impl Step<Right> for Grid<Pos<0, 0>, _, 3, 3>` directly — both sides
are foreign. The macro therefore emits a local newtype, `Grid3x3<P, T>`,
which is owned by the caller; the `Step` and capability impls hang off the
newtype, satisfying the orphan rule while leaving the underlying typestate
machinery in the library.

Once `generic_const_exprs` lands and the impls live in the library, the
newtype goes away too.

---

## What this proves at compile time

* **Off-grid moves don't compile.** `Grid3x3<Pos<2, 2>, _>::right()` fails
  the `Self: Step<Right>` bound — no impl exists for the right edge.
* **State-specific methods don't compile away from their state.**
  `rotate_view()` on `Grid3x3<Pos<1, 1>, _>` fails because `Pos<1, 1>: Corner`
  isn't satisfied (`Pos<1, 1>: Interior` is what's true).
* **No downstream crate can invent new positions or directions.** Both
  `Position` and `Direction` are sealed, so the state alphabet is closed.
* **No runtime tag anywhere.** `PhantomData<P>` is zero-sized; `Observer` is
  generic over the next position, so there is no `enum Position` allocation
  per step.

---

## Layout

```text
typed-state-grid/
├── crates/
│   ├── typed-state-grid/        # library: Pos, Direction, Step, Observer, Grid
│   ├── typed-state-grid-macro/  # proc macro: grid!(W, H)
│   └── samples/                 # runnable demo
└── README.md
```

---

## Acknowledgements

* [`typed-grid-rs`](https://github.com/tgrospic/typed-grid-rs) by **tgrospic** —
  the original inspiration. This crate is a study in how the same compile-time
  guarantee can be reframed through the typestate pattern.
* Cliffle, *[The Typestate Pattern in Rust](https://cliffle.com/blog/rust-typestate/)*.
* Crichton, *[Typestate — Type-Driven API Design in Rust](https://willcrichton.net/rust-api-type-patterns/typestate.html)*.

## License

MIT.

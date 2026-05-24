//! Demonstrates the idiomatic typestate redesign of `typed-grid-rs`.
//!
//! Every illegal move and every misused capability is rejected by the type
//! checker — there is no runtime branch anywhere.

use typed_state_grid::{Observer, Pos, Position, grid};

// Generates `Grid3x3<P, T>` plus all the Step / capability impls.
grid!(3, 3);

#[derive(Default, Debug)]
struct Trace {
    steps: usize,
}

impl Observer for Trace {
    fn moved<P: Position>(&mut self) {
        self.steps += 1;
        println!("  → ({}, {})", P::X, P::Y);
    }
}

fn main() {
    println!("== walking the grid ==");
    let g: Grid3x3<Pos<0, 0>, Trace> = Grid3x3::new(Trace::default());
    let g = g.right(); //   Pos<0,0> → Pos<1,0>
    let g = g.right(); //   Pos<1,0> → Pos<2,0>
    let g = g.down(); //    Pos<2,0> → Pos<2,1>
    let g = g.down(); //    Pos<2,1> → Pos<2,2>
    let g = g.left(); //    Pos<2,2> → Pos<1,2>
    println!("total steps: {}\n", g.state().steps);

    // ---- compile errors below (uncomment to see them) ----

    // `Pos<2, 2>` has no `Step<Right>` impl — there is no `Pos<3, 2>` cell.
    // let _ = g.right();
    //
    // error[E0277]: the trait bound `Grid3x3<Pos<2, 2>, Trace>:
    //   typed_state_grid::Step<typed_state_grid::Right>` is not satisfied

    println!("== capability methods ==");
    let corner: Grid3x3<Pos<0, 0>, ()> = Grid3x3::new(());
    let corner = corner.rotate_view(); // OK — Pos<0,0>: Corner
    println!("at corner: {:?}", corner.corner_coords());

    let edge: Grid3x3<Pos<1, 0>, ()> = Grid3x3::new(());
    println!("on edge:   {}", edge.on_edge());

    let interior: Grid3x3<Pos<1, 1>, ()> = Grid3x3::new(());
    println!("interior:  {}\n", interior.in_interior());

    // `rotate_view` does not exist for `Edge` or `Interior` — calling it from
    // a non-corner is a compile error, not a panic:
    //
    // let _ = interior.rotate_view();
    //
    // error[E0599]: no method named `rotate_view` found for struct
    //   `Grid3x3<Pos<1, 1>, _>` in the current scope
    //   the method is available for `Grid3x3<Pos<1, 1>, _>` only if the trait
    //   bound `Pos<1, 1>: Corner` is satisfied

    println!("== generic over capability ==");
    print_corner(corner);
}

/// Code that is generic over *any* corner of *this* grid shape. Demonstrates
/// that capability traits aren't just gates — they're also genuine bounds you
/// can program against.
fn print_corner<P: Corner, T>(g: Grid3x3<P, T>) {
    let (x, y) = g.corner_coords();
    println!("generic corner handler: ({}, {})", x, y);
}

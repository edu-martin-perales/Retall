//! Motor de nesting 2D de `retall`.
//!
//! Compila para `wasm32-unknown-unknown` (SPEC.md §4.3).
//!
//! # Ejemplo
//!
//! ```
//! use retall_core::{CutType, Length, Margins, Order, PieceType, Rotation, solve};
//!
//! let piece = PieceType {
//!     width: Length(40),
//!     height: Length(30),
//!     quantity: 3,
//!     rotation: Rotation::Quarter,
//! };
//! let order = Order::new(
//!     Length(100),
//!     Length(62),
//!     Margins::default(),
//!     Length(2),
//!     CutType::Free,
//!     vec![piece],
//! )?;
//! let solution = solve(&order)?;
//! assert_eq!(solution.sheets().len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod first_fit;
mod free;
mod guillotine2;
mod order;
mod shelf;
mod solution;
mod solve;

pub use order::{
    CutType, Length, MAX_LENGTH, MAX_PIECES, Margins, Order, OrderError, PieceType, Rotation,
};
pub use solution::{Area, CutDirection, CutNode, CutPart, Placement, Sheet, Solution};
pub use solve::{SolveError, solve};

#![cfg_attr(not(test), no_std)]

pub mod board;
pub mod engine;

pub use board::{
    CellId, Coord, Player, Piece, PieceKind, NUM_CELLS, cell_id, coord_of, step_diag, step_ortho,
};
pub use engine::{GameState, Move};

//! 96-square hexagonal 3-player chess board geometry.

/// Total number of squares on the 3-wing hexagonal board (`3 * 4 * 8`).
pub const NUM_CELLS: usize = 96;

/// Linear square index (`0..96`).
pub type CellId = u8;

/// The three players seated around the hexagonal board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Player {
    White = 0,
    Crimson = 1,
    Obsidian = 2,
}

impl Player {
    pub const ALL: [Player; 3] = [Player::White, Player::Crimson, Player::Obsidian];

    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::White),
            1 => Some(Self::Crimson),
            2 => Some(Self::Obsidian),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::White => Self::Crimson,
            Self::Crimson => Self::Obsidian,
            Self::Obsidian => Self::White,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Crimson => "Crimson",
            Self::Obsidian => "Obsidian",
        }
    }
}

/// Standard chess piece kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PieceKind {
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

impl PieceKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Pawn),
            2 => Some(Self::Knight),
            3 => Some(Self::Bishop),
            4 => Some(Self::Rook),
            5 => Some(Self::Queen),
            6 => Some(Self::King),
            _ => None,
        }
    }
}

/// A chess piece owned by a [`Player`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub player: Player,
    pub kind: PieceKind,
}

impl Piece {
    #[must_use]
    pub const fn new(player: Player, kind: PieceKind) -> Self {
        Self { player, kind }
    }

    /// Packs into `(player << 4) | kind` for compact FFI transfer.
    #[must_use]
    pub const fn pack(self) -> u8 {
        ((self.player as u8) << 4) | (self.kind as u8)
    }
}

/// Sector-local board coordinate: `sector ∈ 0..3`, `rank ∈ 0..4`, `file ∈ 0..8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coord {
    pub sector: u8,
    pub rank: u8,
    pub file: u8,
}

/// Converts `(sector, rank, file)` to a linear [`CellId`] (`0..96`).
#[must_use]
pub const fn cell_id(sector: u8, rank: u8, file: u8) -> CellId {
    sector * 32 + rank * 8 + file
}

/// Converts a linear [`CellId`] (`0..96`) to [`Coord`].
#[must_use]
pub const fn coord_of(id: CellId) -> Coord {
    Coord {
        sector: id / 32,
        rank: (id % 32) / 8,
        file: id % 8,
    }
}

/// Steps one square orthogonally from `id` in local `(dr, df)` (`dr, df ∈ {-1, 0, 1}`, `|dr|+|df| == 1`).
/// Returns `Some((next_cell, new_dr, new_df))` preserving ray direction across center seams.
#[must_use]
pub const fn step_ortho(id: CellId, dr: i8, df: i8) -> Option<(CellId, i8, i8)> {
    let c = coord_of(id);
    let nf = c.file as i8 + df;
    if nf < 0 || nf >= 8 {
        return None;
    }
    let nr = c.rank as i8 + dr;
    if nr < 0 {
        return None;
    }
    if nr < 4 {
        return Some((cell_id(c.sector, nr as u8, nf as u8), dr, df));
    }
    // Crossing center seam from rank 3 with dr == +1 (df == 0).
    let next_sector = if c.file < 4 {
        (c.sector + 2) % 3
    } else {
        (c.sector + 1) % 3
    };
    let next_file = 7 - c.file;
    Some((cell_id(next_sector, 3, next_file), -dr, -df))
}

/// Steps one square diagonally from `id` in local `(dr, df)` (`dr, df ∈ {-1, 1}`).
/// Returns `Some((next_cell, new_dr, new_df))` for rays staying within a wing or crossing
/// the left/right center seams cleanly.
#[must_use]
pub const fn step_diag(id: CellId, dr: i8, df: i8) -> Option<(CellId, i8, i8)> {
    let c = coord_of(id);
    let nf = c.file as i8 + df;
    if nf < 0 || nf >= 8 {
        return None;
    }
    let nr = c.rank as i8 + dr;
    if nr < 0 {
        return None;
    }
    if nr < 4 {
        return Some((cell_id(c.sector, nr as u8, nf as u8), dr, df));
    }
    // Crossing center seam from rank 3 with dr == +1.
    // If the step crosses between left half (file <= 3) and right half (file >= 4) at the center vertex,
    // handle via rosette center links instead of a single directional ray.
    if (c.file < 4 && nf >= 4) || (c.file >= 4 && nf < 4) {
        return None;
    }
    let next_sector = if c.file < 4 {
        (c.sector + 2) % 3
    } else {
        (c.sector + 1) % 3
    };
    let next_file = 7 - (nf as u8);
    Some((cell_id(next_sector, 3, next_file), -dr, -df))
}

/// Returns the two symmetric rosette center-vertex diagonal neighbors if `id` is on `(rank 3, file 3|4)`.
#[must_use]
pub const fn rosette_diag_neighbors(id: CellId) -> [Option<CellId>; 2] {
    let c = coord_of(id);
    if c.rank == 3 && (c.file == 3 || c.file == 4) {
        let s1 = (c.sector + 1) % 3;
        let s2 = (c.sector + 2) % 3;
        [
            Some(cell_id(s1, 3, c.file)),
            Some(cell_id(s2, 3, c.file)),
        ]
    } else {
        [None, None]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ortho_and_diag_steps_are_exact_involutions() {
        for id in 0..(NUM_CELLS as u8) {
            for &(dr, df) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some((next, ndr, ndf)) = step_ortho(id, dr, df) {
                    let back = step_ortho(next, -ndr, -ndf);
                    assert_eq!(back, Some((id, -dr, -df)), "ortho involution failed at {id}");
                }
            }
            for &(dr, df) in &[(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                if let Some((next, ndr, ndf)) = step_diag(id, dr, df) {
                    let back = step_diag(next, -ndr, -ndf);
                    assert_eq!(back, Some((id, -dr, -df)), "diag involution failed at {id}");
                }
            }
        }
    }

    #[test]
    fn rosette_links_are_symmetric() {
        for s in 0..3 {
            for f in [3u8, 4u8] {
                let id = cell_id(s, 3, f);
                for n in rosette_diag_neighbors(id).into_iter().flatten() {
                    let back = rosette_diag_neighbors(n);
                    assert!(back.contains(&Some(id)));
                }
            }
        }
    }
}

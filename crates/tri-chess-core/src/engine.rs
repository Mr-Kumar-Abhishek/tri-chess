//! 3-player hexagonal chess rules, legal move generation, check/checkmate, and move history.

use crate::board::{
    CellId, NUM_CELLS, Piece, PieceKind, Player, cell_id, coord_of, rosette_diag_neighbors,
    step_diag, step_ortho,
};

/// Maximum number of half-moves recorded in `GameState`.
pub const MAX_MOVES: usize = 256;

/// A single move from `from` square to `to` square.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Move {
    pub from: CellId,
    pub to: CellId,
}

/// Complete 3-player chess game state (zero heap allocation).
#[derive(Debug, Clone)]
pub struct GameState {
    pub cells: [Option<Piece>; NUM_CELLS],
    pub turn: Player,
    pub eliminated: [bool; 3],
    pub in_check: [bool; 3],
    pub winner: Option<Player>,
    pub move_history: [Move; MAX_MOVES],
    pub move_count: usize,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    /// Creates a new standard 3-player chess starting position.
    #[must_use]
    pub const fn new() -> Self {
        let mut cells = [None; NUM_CELLS];
        let back_rank = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];
        let mut s = 0u8;
        while s < 3 {
            let player = match s {
                0 => Player::White,
                1 => Player::Crimson,
                _ => Player::Obsidian,
            };
            let mut f = 0u8;
            while f < 8 {
                cells[cell_id(s, 0, f) as usize] = Some(Piece::new(player, back_rank[f as usize]));
                cells[cell_id(s, 1, f) as usize] = Some(Piece::new(player, PieceKind::Pawn));
                f += 1;
            }
            s += 1;
        }

        Self {
            cells,
            turn: Player::White,
            eliminated: [false; 3],
            in_check: [false; 3],
            winner: None,
            move_history: [Move { from: 0, to: 0 }; MAX_MOVES],
            move_count: 0,
        }
    }

    /// Generates all legal destination squares from `from` for the current `turn` player.
    /// Returns the number of legal moves written into `out`.
    pub fn legal_moves_from(&self, from: CellId, out: &mut [CellId; NUM_CELLS]) -> usize {
        if self.winner.is_some() || from as usize >= NUM_CELLS {
            return 0;
        }
        let Some(piece) = self.cells[from as usize] else {
            return 0;
        };
        if piece.player != self.turn || self.eliminated[piece.player as usize] {
            return 0;
        }

        let mut pseudo = [0u8; NUM_CELLS];
        let pseudo_count = self.pseudo_moves_from(from, piece, &mut pseudo);
        let mut legal_count = 0usize;
        for &to in &pseudo[..pseudo_count] {
            if !self.leaves_king_in_check(from, to, piece.player)
                && !contains_cell(&out[..legal_count], to)
            {
                out[legal_count] = to;
                legal_count += 1;
            }
        }
        legal_count
    }

    /// Attempts to play a legal move `from -> to`. Returns `true` if applied.
    pub fn make_move(&mut self, from: CellId, to: CellId) -> bool {
        if self.winner.is_some() {
            return false;
        }
        let mut legal = [0u8; NUM_CELLS];
        let count = self.legal_moves_from(from, &mut legal);
        if !contains_cell(&legal[..count], to) {
            return false;
        }

        self.apply_raw_move(from, to);
        if self.move_count < MAX_MOVES {
            self.move_history[self.move_count] = Move { from, to };
            self.move_count += 1;
        }

        self.advance_turn_and_check_status();
        true
    }

    fn apply_raw_move(&mut self, from: CellId, to: CellId) {
        let Some(mut piece) = self.cells[from as usize].take() else {
            return;
        };
        // Auto-promote pawns reaching any opponent's back rank (rank 0 in another sector).
        if piece.kind == PieceKind::Pawn {
            let dest = coord_of(to);
            if dest.rank == 0 && dest.sector != (piece.player as u8) {
                piece.kind = PieceKind::Queen;
            }
        }
        // If a king is captured directly (e.g. in custom test setups), eliminate that player.
        if let Some(captured) = self.cells[to as usize]
            && captured.kind == PieceKind::King
        {
            self.eliminate_player(captured.player);
        }
        self.cells[to as usize] = Some(piece);
    }

    fn eliminate_player(&mut self, p: Player) {
        self.eliminated[p as usize] = true;
        self.in_check[p as usize] = false;
        for cell in &mut self.cells {
            if let Some(piece) = cell
                && piece.player == p
            {
                *cell = None;
            }
        }
    }

    fn advance_turn_and_check_status(&mut self) {
        // Update check flags for all remaining active players.
        for p in Player::ALL {
            if !self.eliminated[p as usize] {
                self.in_check[p as usize] = self.is_king_in_check(p);
            }
        }

        // Advance turn to the next non-eliminated player, checking for checkmate.
        for _ in 0..3 {
            self.turn = self.turn.next();
            let cur = self.turn;
            if self.eliminated[cur as usize] {
                continue;
            }
            if !self.player_has_any_legal_move(cur) && self.in_check[cur as usize] {
                self.eliminate_player(cur);
                continue;
            }
            break;
        }

        let mut alive = 0u8;
        let mut last_alive = None;
        for p in Player::ALL {
            if !self.eliminated[p as usize] {
                alive += 1;
                last_alive = Some(p);
            }
        }
        if alive == 1 {
            self.winner = last_alive;
        }
    }

    fn player_has_any_legal_move(&self, p: Player) -> bool {
        let mut out = [0u8; NUM_CELLS];
        for idx in 0..NUM_CELLS {
            if let Some(piece) = self.cells[idx]
                && piece.player == p
            {
                let mut clone = self.clone();
                clone.turn = p;
                if clone.legal_moves_from(idx as u8, &mut out) > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn leaves_king_in_check(&self, from: CellId, to: CellId, p: Player) -> bool {
        let mut sim = self.clone();
        sim.apply_raw_move(from, to);
        sim.is_king_in_check(p)
    }

    /// Returns `true` if `player`'s King is attacked by any active opponent.
    #[must_use]
    pub fn is_king_in_check(&self, player: Player) -> bool {
        let Some(king_pos) = self.find_king(player) else {
            return false;
        };
        let mut buf = [0u8; NUM_CELLS];
        for idx in 0..NUM_CELLS {
            let Some(piece) = self.cells[idx] else {
                continue;
            };
            if piece.player == player || self.eliminated[piece.player as usize] {
                continue;
            }
            let n = self.pseudo_moves_from(idx as u8, piece, &mut buf);
            if contains_cell(&buf[..n], king_pos) {
                return true;
            }
        }
        false
    }

    fn find_king(&self, player: Player) -> Option<CellId> {
        for (idx, cell) in self.cells.iter().enumerate() {
            if let Some(p) = cell
                && p.player == player
                && p.kind == PieceKind::King
            {
                return Some(idx as u8);
            }
        }
        None
    }

    fn pseudo_moves_from(
        &self,
        from: CellId,
        piece: Piece,
        out: &mut [CellId; NUM_CELLS],
    ) -> usize {
        let mut count = 0usize;
        match piece.kind {
            PieceKind::Pawn => {
                let c = coord_of(from);
                let forward: i8 = if c.sector == (piece.player as u8) {
                    1
                } else {
                    -1
                };
                // 1 step forward
                if let Some((step1, _, _)) = step_ortho(from, forward, 0)
                    && self.cells[step1 as usize].is_none()
                {
                    push_unique(out, &mut count, step1);
                    // 2 steps from starting pawn rank
                    if c.sector == (piece.player as u8)
                        && c.rank == 1
                        && let Some((step2, _, _)) = step_ortho(step1, forward, 0)
                        && self.cells[step2 as usize].is_none()
                    {
                        push_unique(out, &mut count, step2);
                    }
                }
                // Diagonal captures
                for df in [-1i8, 1i8] {
                    if let Some((cap, _, _)) = step_diag(from, forward, df)
                        && let Some(target) = self.cells[cap as usize]
                        && target.player != piece.player
                    {
                        push_unique(out, &mut count, cap);
                    }
                }
                if forward == 1 {
                    for cap in rosette_diag_neighbors(from).into_iter().flatten() {
                        if let Some(target) = self.cells[cap as usize]
                            && target.player != piece.player
                        {
                            push_unique(out, &mut count, cap);
                        }
                    }
                }
            }
            PieceKind::Knight => {
                for &(dr1, df1) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let Some((s1, ndr1, ndf1)) = step_ortho(from, dr1, df1) else {
                        continue;
                    };
                    let Some((s2, ndr2, _ndf2)) = step_ortho(s1, ndr1, ndf1) else {
                        continue;
                    };
                    // Turn 90 degrees perpendicular to (ndr2, ndf2)
                    let perps = if ndr2 != 0 {
                        [(0, 1), (0, -1)]
                    } else {
                        [(1, 0), (-1, 0)]
                    };
                    for &(pdr, pdf) in &perps {
                        if let Some((dest, _, _)) = step_ortho(s2, pdr, pdf)
                            && self.cells[dest as usize].is_none_or(|t| t.player != piece.player)
                        {
                            push_unique(out, &mut count, dest);
                        }
                    }
                }
            }
            PieceKind::Bishop => {
                self.collect_diag_rays(from, piece.player, out, &mut count);
            }
            PieceKind::Rook => {
                self.collect_ortho_rays(from, piece.player, out, &mut count);
            }
            PieceKind::Queen => {
                self.collect_ortho_rays(from, piece.player, out, &mut count);
                self.collect_diag_rays(from, piece.player, out, &mut count);
            }
            PieceKind::King => {
                for &(dr, df) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some((dest, _, _)) = step_ortho(from, dr, df)
                        && self.cells[dest as usize].is_none_or(|t| t.player != piece.player)
                    {
                        push_unique(out, &mut count, dest);
                    }
                }
                for &(dr, df) in &[(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    if let Some((dest, _, _)) = step_diag(from, dr, df)
                        && self.cells[dest as usize].is_none_or(|t| t.player != piece.player)
                    {
                        push_unique(out, &mut count, dest);
                    }
                }
                for dest in rosette_diag_neighbors(from).into_iter().flatten() {
                    if self.cells[dest as usize].is_none_or(|t| t.player != piece.player) {
                        push_unique(out, &mut count, dest);
                    }
                }
            }
        }
        count
    }

    fn collect_ortho_rays(
        &self,
        from: CellId,
        owner: Player,
        out: &mut [CellId; NUM_CELLS],
        count: &mut usize,
    ) {
        for &(dr0, df0) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let mut cur = from;
            let (mut dr, mut df) = (dr0, df0);
            for _ in 0..16 {
                let Some((next, ndr, ndf)) = step_ortho(cur, dr, df) else {
                    break;
                };
                if next == from {
                    break;
                }
                match self.cells[next as usize] {
                    None => {
                        push_unique(out, count, next);
                        cur = next;
                        dr = ndr;
                        df = ndf;
                    }
                    Some(t) => {
                        if t.player != owner {
                            push_unique(out, count, next);
                        }
                        break;
                    }
                }
            }
        }
    }

    fn collect_diag_rays(
        &self,
        from: CellId,
        owner: Player,
        out: &mut [CellId; NUM_CELLS],
        count: &mut usize,
    ) {
        for &(dr0, df0) in &[(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let mut cur = from;
            let (mut dr, mut df) = (dr0, df0);
            for _ in 0..16 {
                let Some((next, ndr, ndf)) = step_diag(cur, dr, df) else {
                    break;
                };
                if next == from {
                    break;
                }
                match self.cells[next as usize] {
                    None => {
                        push_unique(out, count, next);
                        cur = next;
                        dr = ndr;
                        df = ndf;
                    }
                    Some(t) => {
                        if t.player != owner {
                            push_unique(out, count, next);
                        }
                        break;
                    }
                }
            }
        }
        for dest in rosette_diag_neighbors(from).into_iter().flatten() {
            if self.cells[dest as usize].is_none_or(|t| t.player != owner) {
                push_unique(out, count, dest);
            }
        }
    }
}

fn push_unique(out: &mut [CellId; NUM_CELLS], count: &mut usize, cell: CellId) {
    if *count < NUM_CELLS && !contains_cell(&out[..*count], cell) {
        out[*count] = cell;
        *count += 1;
    }
}

fn contains_cell(slice: &[CellId], cell: CellId) -> bool {
    slice.contains(&cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_board_has_48_pieces_and_white_starts() {
        let g = GameState::new();
        assert_eq!(g.turn, Player::White);
        let total = g.cells.iter().filter(|c| c.is_some()).count();
        assert_eq!(total, 48);
        assert_eq!(
            g.cells[cell_id(0, 0, 4) as usize],
            Some(Piece::new(Player::White, PieceKind::King))
        );
        assert_eq!(
            g.cells[cell_id(1, 0, 4) as usize],
            Some(Piece::new(Player::Crimson, PieceKind::King))
        );
        assert_eq!(
            g.cells[cell_id(2, 0, 4) as usize],
            Some(Piece::new(Player::Obsidian, PieceKind::King))
        );
    }

    #[test]
    fn pawn_double_step_and_turn_rotation_across_three_players() {
        let mut g = GameState::new();
        let mut out = [0u8; NUM_CELLS];
        // White e2 -> e4
        let w_from = cell_id(0, 1, 4);
        let n = g.legal_moves_from(w_from, &mut out);
        assert_eq!(n, 2);
        assert!(g.make_move(w_from, cell_id(0, 3, 4)));
        assert_eq!(g.turn, Player::Crimson);

        // Crimson e2 -> e4
        let c_from = cell_id(1, 1, 4);
        assert!(g.make_move(c_from, cell_id(1, 3, 4)));
        assert_eq!(g.turn, Player::Obsidian);

        // Obsidian e2 -> e4
        let o_from = cell_id(2, 1, 4);
        assert!(g.make_move(o_from, cell_id(2, 3, 4)));
        assert_eq!(g.turn, Player::White);
        assert_eq!(g.move_count, 3);
    }

    #[test]
    fn rook_crosses_center_seam_and_delivers_check() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.cells[cell_id(0, 0, 0) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(1, 2, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        // White Rook at (0, 3, 4) attacks across center seam to (1, 3, 3) -> (1, 2, 3)!
        assert!(g.is_king_in_check(Player::Crimson));
        assert!(!g.is_king_in_check(Player::Obsidian));
    }

    #[test]
    fn checkmate_eliminates_player_and_last_standing_wins() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 2, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Queen));
        g.cells[cell_id(0, 2, 1) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        // Crimson cornered at (1, 0, 0)
        g.cells[cell_id(1, 0, 0) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(1, 1, 1) as usize] = Some(Piece::new(Player::White, PieceKind::Queen));
        // Obsidian already eliminated
        g.eliminated[Player::Obsidian as usize] = true;

        // White moves Rook from (0, 2, 1) to (1, 0, 1)? Simpler: move Queen to (1, 1, 0) defended by another Rook at (1, 2, 0)
        g.cells[cell_id(1, 1, 1) as usize] = None;
        g.cells[cell_id(1, 2, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(1, 1, 2) as usize] = Some(Piece::new(Player::White, PieceKind::Queen));
        assert!(g.make_move(cell_id(1, 1, 2), cell_id(1, 1, 0)));
        assert!(g.eliminated[Player::Crimson as usize]);
        assert_eq!(g.winner, Some(Player::White));
    }

    #[test]
    fn knight_check_must_be_captured_or_evaded() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 0, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        // Crimson Knight on (0, 2, 3) checks White King at (0, 0, 4).
        g.cells[cell_id(0, 2, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Knight));
        g.cells[cell_id(1, 0, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));
        g.in_check[Player::White as usize] = true;

        assert!(g.is_king_in_check(Player::White));
        // Rook on (0, 0, 0) cannot make an unrelated move while King is in Knight check.
        assert!(!g.make_move(cell_id(0, 0, 0), cell_id(0, 1, 0)));
        // White King can evade to (0, 0, 3).
        assert!(g.make_move(cell_id(0, 0, 4), cell_id(0, 0, 3)));
        assert!(!g.is_king_in_check(Player::White));
    }

    #[test]
    fn bishop_check_across_seam_and_rosette_vertex() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 3, 3) as usize] = Some(Piece::new(Player::White, PieceKind::Bishop));
        // Crimson King on (1, 3, 3) is attacked via rosette center vertex.
        g.cells[cell_id(1, 3, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        // Obsidian King on (2, 2, 4) is not on (2, 3, 3), so test both rosette & seam.
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        assert!(g.is_king_in_check(Player::Crimson));
        assert!(!g.is_king_in_check(Player::Obsidian));

        // Now test regular diagonal seam crossing: White Bishop at (0, 3, 2) -> (2, 3, 4) -> (2, 2, 3).
        g.cells[cell_id(0, 3, 3) as usize] = None;
        g.cells[cell_id(0, 3, 2) as usize] = Some(Piece::new(Player::White, PieceKind::Bishop));
        g.cells[cell_id(2, 0, 4) as usize] = None;
        g.cells[cell_id(2, 2, 3) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));
        assert!(g.is_king_in_check(Player::Obsidian));
    }

    #[test]
    fn queen_check_and_block_or_capture_resolution() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 1, 2) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Queen));
        g.cells[cell_id(1, 0, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        assert!(g.is_king_in_check(Player::White));
        // Interposing the Rook at (0, 1, 4) resolves the Queen check.
        assert!(g.make_move(cell_id(0, 1, 2), cell_id(0, 1, 4)));
        assert!(!g.is_king_in_check(Player::White));
    }

    #[test]
    fn pawn_check_diagonal_and_promotion_check() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        // White Pawn in Crimson wing at (1, 1, 2) advancing toward (1, 0, 2) where it promotes to Queen and checks (1, 0, 5).
        g.cells[cell_id(1, 1, 2) as usize] = Some(Piece::new(Player::White, PieceKind::Pawn));
        g.cells[cell_id(1, 0, 5) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        assert!(!g.is_king_in_check(Player::Crimson));
        assert!(g.make_move(cell_id(1, 1, 2), cell_id(1, 0, 2)));
        assert_eq!(
            g.cells[cell_id(1, 0, 2) as usize],
            Some(Piece::new(Player::White, PieceKind::Queen))
        );
        assert!(g.in_check[Player::Crimson as usize]);

        // Direct diagonal Pawn check: Crimson Pawn at (0, 1, 3) checks White King at (0, 0, 4) (since Crimson pawn forward in sector 0 is -1).
        g.cells[cell_id(0, 1, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Pawn));
        assert!(g.is_king_in_check(Player::White));
    }

    #[test]
    fn absolute_pin_prevents_exposing_own_king() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 1, 4) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Rook));
        g.cells[cell_id(1, 0, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        // Pinned Rook cannot move sideways off file 4.
        assert!(!g.make_move(cell_id(0, 1, 4), cell_id(0, 1, 5)));
        // Pinned Rook can capture the pinner along file 4.
        assert!(g.make_move(cell_id(0, 1, 4), cell_id(0, 3, 4)));
    }

    #[test]
    fn discovered_check_sets_opponent_in_check() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 2, 4) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::White, PieceKind::Knight));
        g.cells[cell_id(1, 1, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        assert!(!g.is_king_in_check(Player::Crimson));
        // Moving the Knight out of (0, 3, 4) discovers Rook check across seam to (1, 3, 3) -> (1, 1, 3).
        assert!(g.make_move(cell_id(0, 3, 4), cell_id(0, 1, 5)));
        assert!(g.in_check[Player::Crimson as usize]);
    }

    #[test]
    fn double_check_requires_king_move_only() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 1, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        // Double check from Crimson Rook (0, 3, 4) + Crimson Knight (0, 2, 3).
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Rook));
        g.cells[cell_id(0, 2, 3) as usize] = Some(Piece::new(Player::Crimson, PieceKind::Knight));
        g.cells[cell_id(1, 0, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        // Blocking the Rook with White Rook at (0, 1, 4) fails because Knight still checks.
        assert!(!g.make_move(cell_id(0, 1, 0), cell_id(0, 1, 4)));
        // King moving to (0, 0, 3) escapes both checks.
        assert!(g.make_move(cell_id(0, 0, 4), cell_id(0, 0, 3)));
    }

    #[test]
    fn three_way_simultaneous_check_from_both_opponents() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::Crimson;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(1, 0, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));
        // Both White Rook (1, 0, 0) and Obsidian Rook (1, 2, 4) check Crimson King at (1, 0, 4).
        g.cells[cell_id(1, 0, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(1, 2, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::Rook));

        assert!(g.is_king_in_check(Player::Crimson));
        // Moving along rank 0 stays in White Rook check; moving along file 4 stays in Obsidian Rook check.
        assert!(!g.make_move(cell_id(1, 0, 4), cell_id(1, 0, 5)));
        assert!(!g.make_move(cell_id(1, 0, 4), cell_id(1, 1, 4)));
        // Diagonal step to (1, 1, 5) escapes both Rooks.
        assert!(g.make_move(cell_id(1, 0, 4), cell_id(1, 1, 5)));
        assert!(!g.is_king_in_check(Player::Crimson));
    }

    #[test]
    fn king_cannot_move_into_check_or_adjacent_enemy_king() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 1, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(0, 3, 4) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        // White King cannot step to (0, 2, 4) adjacent to Crimson King.
        assert!(!g.make_move(cell_id(0, 1, 4), cell_id(0, 2, 4)));
        // White King can step back to (0, 0, 4).
        assert!(g.make_move(cell_id(0, 1, 4), cell_id(0, 0, 4)));
    }

    #[test]
    fn three_player_checkmate_eliminates_one_and_continues_match() {
        let mut g = GameState::new();
        g.cells = [None; NUM_CELLS];
        g.turn = Player::White;
        g.cells[cell_id(0, 0, 4) as usize] = Some(Piece::new(Player::White, PieceKind::King));
        g.cells[cell_id(1, 0, 0) as usize] = Some(Piece::new(Player::Crimson, PieceKind::King));
        g.cells[cell_id(1, 2, 0) as usize] = Some(Piece::new(Player::White, PieceKind::Rook));
        g.cells[cell_id(1, 1, 2) as usize] = Some(Piece::new(Player::White, PieceKind::Queen));
        // Obsidian is still alive with a King.
        g.cells[cell_id(2, 0, 4) as usize] = Some(Piece::new(Player::Obsidian, PieceKind::King));

        assert!(g.make_move(cell_id(1, 1, 2), cell_id(1, 1, 0)));
        assert!(g.eliminated[Player::Crimson as usize]);
        assert!(g.winner.is_none());
        // Crimson's turn is skipped and Obsidian moves next.
        assert_eq!(g.turn, Player::Obsidian);
    }
}

# Game Design Document (GDD) — Tri-Chess (3-Player Hexagonal Chess)

## 1. High Concept
**Tri-Chess** is a 3-player turn-based strategy variant of chess played on a **96-square hexagonal rosette board** (`3 sectors × 4 ranks × 8 files`), implemented as a zero-dependency `#![no_std]` Rust core compiled to WebAssembly (`wasm32-unknown-unknown`) and deployed on GitHub Pages with **generated PvP invite links**.

## 2. Core Pillars
1. **True 3-Way Tactical Balance:** Three symmetric wings (`White`, `Crimson`, `Obsidian`) meet at a central hexagonal rosette where every orthogonal and diagonal ray crosses cleanly between sectors.
2. **Instant Browser PvP via Generated Link:** Zero backend server required — players either share live WebRTC P2P seat links (`?room=TRI-XXXX&seat=1|2`) or async state-encoded turn links (`?moves=<hex>&seat=<0|1|2>`).
3. **Deterministic Rust/WASM Authority:** All legal move generation, pin/check filtering, promotion, and checkmate elimination run inside the compiled Rust WASM binary.

## 3. Board Geometry (96 Squares)
- **Layout:** Three 8×4 wings (`sector ∈ {0, 1, 2}`, `rank ∈ {0..3}`, `file ∈ {0..7}`).
- **Cell Addressing:** `cell_id = sector * 32 + rank * 8 + file`.
- **Center-Seam Crossing (`rank = 3`):**
  - Left half (`file 0..3`) of sector `s` borders right half (`file 7..4`) of sector `(s + 2) mod 3`.
  - Right half (`file 4..7`) of sector `s` borders left half (`file 3..0`) of sector `(s + 1) mod 3`.
  - Crossing a seam inverts the local `(dr, df)` ray vector (`(-dr, -df)`) so straight lines continue cleanly into the neighboring player's wing.
  - At the central rosette vertex (`rank = 3, file ∈ {3, 4}`), same-color center squares connect symmetrically across all three wings.

## 4. Pieces, Turn Order & Elimination
- **Starting Setup (48 Pieces):** Each player starts with 16 standard chess pieces (`R N B Q K B N R` on `rank 0`, `8 Pawns` on `rank 1`).
- **Turn Order:** `White → Crimson → Obsidian → White` (skipping any eliminated player).
- **Pawn Rules:** Pawns advance 1 square (or 2 from home `rank 1`) toward the center (`dr = +1` in home sector) and move away from the center (`dr = -1`) once inside an opponent's sector. Pawns auto-promote to **Queen** upon reaching any opponent's back rank (`rank = 0`).
- **Checkmate & Elimination:** If a player has zero legal moves while in check, that player is **eliminated**, their pieces are removed from the board, and play continues between the remaining players. The last player standing wins.

## 5. Multiplayer & UX Flow
- **Create PvP Room:** Generates a unique Room ID and two seat-locked invite URLs (Crimson & Obsidian). White plays locally as WebRTC host; peers sync move history automatically.
- **Async Turn Link:** Every move updates a compact hex-encoded `?moves=...` URL that can be copied and sent over any chat app.
- **Local Hotseat:** Allows one or more players to test or play all three seats on a single device.

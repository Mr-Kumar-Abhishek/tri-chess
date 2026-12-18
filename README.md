# Tri-Chess — 3-Player Hexagonal Chess (Rust + WASM)

A **3-player hexagonal chess** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring **PvP multiplayer via generated invite links** (live WebRTC P2P + async URL-encoded turn links) and deployed on **GitHub Pages**.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/tri-chess/](https://mr-kumar-abhishek.github.io/tri-chess/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Features
- **96-Square Hexagonal Rosette Board:** 3 symmetric 8×4 wings (`White`, `Crimson`, `Obsidian`) with exact center-seam orthogonal/diagonal ray crossing and rosette center links.
- **Full 3-Player Chess Rules:** Legal move generation, self-check filtering, cross-wing Pawn promotion, checkmate elimination, and last-player-standing victory.
- **PvP via Generated Link:**
  - **Create PvP Room:** Generates seat-locked WebRTC P2P invite URLs (`?room=TRI-XXXX&seat=1` for Crimson, `?room=TRI-XXXX&seat=2` for Obsidian).
  - **Async Turn Link:** Encodes full move history into `?moves=<hex>&seat=<next>` for asynchronous play.
  - **Local Hotseat Mode:** Play all 3 seats on one screen.

## Workspace Crates
- `crates/tri-chess-core`: `#![no_std]` 96-square 3-player chess engine.
- `crates/tri-chess-wasm`: `#![cfg_attr(target_arch = "wasm32", no_std)]` WebAssembly C-ABI bindings.
- `web/`: Interactive SVG board, WASM loader, PeerJS WebRTC P2P client, and docs viewer.

## Build & Test

```bash
cargo test --workspace
cargo build -p tri-chess-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).

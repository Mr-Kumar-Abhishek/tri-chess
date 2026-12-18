# Software Development Life Cycle (SDLC) — Tri-Chess

## 1. Process Model
Tri-Chess follows an **Iterative & Incremental Agile SDLC** structured around strict Test-Driven Development (TDD) in Rust (`tri-chess-core` + `tri-chess-wasm`), automated CI builds, and continuous static deployment to GitHub Pages.

## 2. System Architecture

```mermaid
flowchart LR
  UI["Browser SVG UI (web/index.html + app.js)"] -->|"C-ABI FFI"| WASM["tri-chess-wasm (no_std cdylib)"]
  WASM --> CORE["tri-chess-core (96-sq Engine)"]
  UI <-->|"WebRTC DataChannel (PeerJS)"| PEER["Opponent Browsers (Crimson / Obsidian)"]
  UI -->|"URL ?moves=hex&seat=n"| LINK["Async Shareable Turn Link"]
```

## 3. SDLC Phases & Artifacts

| Phase | Activities | Deliverables |
|---|---|---|
| **1. Planning & Requirements** | Define 96-square geometry, 3-player checkmate rules, zero-backend PvP link requirements | `docs/GDD.md`, `docs/AGILE-SPRINTS.md` |
| **2. Design** | Design `board.rs` involution math, `GameState` fixed-size arrays, C-ABI FFI surface, SVG bilinear projection | `docs/SDLC.md`, module APIs |
| **3. Implementation** | Implement `tri-chess-core`, `tri-chess-wasm` (`#![cfg_attr(target_arch="wasm32", no_std)]`), and `web/` SVG + PeerJS frontend | `crates/*`, `web/*` |
| **4. Verification (TDD & CI)** | Unit tests for involutions, 3-way turn rotation, cross-seam check, checkmate elimination, WASM FFI; release `wasm32-unknown-unknown` build | `.github/workflows/ci.yml` |
| **5. Deployment** | Automated build & push of `tri_chess_wasm.wasm`, `web/`, and `docs/` to `gh-pages` branch | `.github/workflows/pages.yml` |
| **6. Maintenance** | Track post-release enhancements via GitHub Issues & Sprint retrospectives | Backlog updates |

## 4. Quality Assurance & Risk Management
- **Zero-Dependency `#![no_std]` Core:** Eliminates supply-chain drift and keeps the compiled `.wasm` binary compact.
- **Involution Property Tests:** Automated tests verify that every orthogonal and diagonal step across center seams is an exact bidirectional inverse.
- **Connectivity Fallback:** If a player's network blocks WebRTC STUN/ICE, the UI automatically supports copyable `?moves=<hex>` async turn links so matches never stall.

# Agile Sprints & Product Backlog — Tri-Chess

## 1. Product Vision & Epics
Deliver a playable, rule-accurate **3-Player Hexagonal Chess** web application powered by **Rust + WebAssembly**, featuring **generated PvP invite links** and full **GitHub Pages** CI/CD automation.

- **Epic E1:** 96-Square Hexagonal Board Geometry & Core Rules (`tri-chess-core`)
- **Epic E2:** Zero-Dependency Rust WASM C-ABI Layer (`tri-chess-wasm`)
- **Epic E3:** Interactive SVG Board & PvP Link Multiplayer (`web/`)
- **Epic E4:** Documentation, CI/CD & GitHub Pages Release

---

## 2. Sprint Plan & Execution Log

### Sprint 1 — Hexagonal Board Geometry & Core Engine (13 Story Points)
- **US-1.1 (5 pts):** As a player, I want a 96-square 3-wing hexagonal board with exact center-seam coordinate transitions so pieces move seamlessly between all three wings.
  - *Acceptance Criteria:* `step_ortho` and `step_diag` pass involution unit tests across all 96 cells.
- **US-1.2 (5 pts):** As a player, I want legal move generation for Pawns, Knights, Bishops, Rooks, Queens, and Kings with self-check filtering.
  - *Acceptance Criteria:* Cross-seam check detection and 3-player turn rotation (`White -> Crimson -> Obsidian`) pass unit tests.
- **US-1.3 (3 pts):** As a player, I want checkmated players to be eliminated and the last standing player declared winner.
  - *Acceptance Criteria:* Checkmate elimination removes the defeated player's pieces and sets `winner`.

### Sprint 2 — Rust WASM C-ABI Bindings (5 Story Points)
- **US-2.1 (5 pts):** As the frontend, I need `#![no_std]` C-ABI exports (`tc_init`, `tc_cell`, `tc_turn`, `tc_legal_moves_from`, `tc_make_move`, `tc_move_from`, `tc_move_to`) compiled to `wasm32-unknown-unknown`.
  - *Acceptance Criteria:* `cargo test -p tri-chess-wasm` passes and `wasm32-unknown-unknown --release` builds cleanly.

### Sprint 3 — Interactive SVG Frontend & PvP Link Generation (13 Story Points)
- **US-3.1 (5 pts):** As a player, I want a crisp SVG 96-square hexagonal board with distinct piece colors for White, Crimson, and Obsidian and legal-move highlights.
- **US-3.2 (5 pts):** As a host, I want to click **Create PvP Room** to generate shareable Crimson and Obsidian invite links backed by WebRTC P2P sync.
- **US-3.3 (3 pts):** As an async player, I want a live **Async Turn Link** (`?moves=<hex>&seat=<next>`) updated after every move.

### Sprint 4 — Docs, CI/CD & GitHub Pages Deployment (5 Story Points)
- **US-4.1 (3 pts):** Publish `GDD.md`, `SDLC.md`, and `AGILE-SPRINTS.md` with an in-app viewer (`web/docs.html`).
- **US-4.2 (2 pts):** Configure `.github/workflows/ci.yml` and `.github/workflows/pages.yml` to test, build `.wasm`, and deploy to `gh-pages`.

---

## 3. Definition of Done (DoD) & Velocity
- **Velocity:** 36 / 36 Story Points completed across 4 sprints.
- **DoD:** Zero compiler warnings, all unit tests passing via `cargo test --workspace`, release WASM build verified in CI, and live site reachable on GitHub Pages.

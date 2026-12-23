# COCOMO II.2000 Post-Architecture Cost & Effort Report — Tri-Chess

## 1. Executive Summary
- **Project:** Tri-Chess (`Mr-Kumar-Abhishek/tri-chess`) — 3-Player Hexagonal Chess in `#![no_std]` Rust + WebAssembly with WebRTC/Async-Link PvP
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **1,695 SLOC** (**1.695 KSLOC**; `2,022` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **5.22 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **2.73 Person-Months**
- **Development Schedule ($TDEV$):** **5.04 Months**
- **Average Staffing:** **0.54 FTE**
- **Estimated Cost (at $10,000 / PM):** **$27,256**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/tri-chess-core/src/lib.rs` | 9 | 6 | Core crate exports |
| `crates/tri-chess-core/src/board.rs` | 229 | 168 | 96-square hexagonal geometry & involutions |
| `crates/tri-chess-core/src/engine.rs` | 716 | 592 | Rules, move gen, check/checkmate, 14 TDD tests |
| `crates/tri-chess-wasm/src/lib.rs` | 205 | 148 | `no_std` WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 91 | 86 | Mobile-friendly HTML5 shell & PvP controls |
| `web/style.css` | 270 | 233 | Responsive layout & touch styles |
| `web/app.js` | 367 | 333 | SVG board, WASM bridge, PeerJS P2P, turn links |
| `web/docs.html` | 52 | 52 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 53 | 49 | GitHub Pages WASM & docs deployment |
| **Total** | **2,022** | **1,695** | **1.695 KSLOC** |

---

## 3. Scale Factors (Exponent $E$)

$$E = B + 0.01 \sum_{j=1}^{5} SF_j = 0.91 + 0.01 \times 17.87 = 1.0887$$

| Factor | Rating | Value | Rationale |
|---|---|---:|---|
| **PREC** (Precedentedness) | Nominal | 3.72 | Standard Rust/WASM stack combined with custom 3-way hex chess |
| **FLEX** (Development Flexibility) | Nominal | 3.04 | Zero-dependency `#![no_std]` constraints + open browser UI |
| **RESL** (Architecture / Risk Resolution) | Nominal | 4.24 | Involution & checkmate TDD tests resolve core geometry risks early |
| **TEAM** (Team Cohesion) | High | 2.19 | Tightly aligned single-repo Rust + frontend workflow |
| **PMAT** (Process Maturity) | Nominal | 4.68 | Automated CI, Clippy, TDD gates, GDD/SDLC/Sprint artifacts |
| **$\sum SF_j$** | — | **17.87** | **$E = 1.0887$** |

---

## 4. Effort Multipliers (EAF = 0.5219)

| Driver | Rating | Multiplier | Driver | Rating | Multiplier |
|---|---|---:|---|---|---:|
| **RELY** | Nominal | 1.00 | **PCAP** | High | 0.88 |
| **DATA** | Low | 0.90 | **PCON** | Nominal | 1.00 |
| **CPLX** | High | 1.17 | **APEX** | Nominal | 1.00 |
| **RUSE** | Nominal | 1.00 | **PLEX** | Nominal | 1.00 |
| **DOCU** | Nominal | 1.00 | **LTEX** | High | 0.91 |
| **TIME** | Nominal | 1.00 | **TOOL** | High | 0.90 |
| **STOR** | Nominal | 1.00 | **SITE** | High | 0.93 |
| **PVOL** | Low | 0.87 | **SCED** | Nominal | 1.00 |
| **ACAP** | High | 0.85 | **$\text{EAF}$** | — | **0.5219** |

---

## 5. Effort, Schedule & Phase Breakdown

- **Nominal Effort:** $PM_{\text{nominal}} = 2.94 \times (1.695)^{1.0887} = \mathbf{5.22\text{ PM}}$
- **Adjusted Effort:** $PM = 5.22 \times 0.5219 = \mathbf{2.73\text{ PM}}$
- **Schedule Exponent:** $F = 0.28 + 0.2 \times (1.0887 - 0.91) = \mathbf{0.3157}$
- **Schedule Duration:** $TDEV = 3.67 \times (2.73)^{0.3157} = \mathbf{5.04\text{ Months}}$
- **Average Staffing:** $2.73 / 5.04 = \mathbf{0.54\text{ FTE}}$

| Lifecycle Phase | Effort Share | Effort (PM) | Schedule Share | Duration (Months) |
|---|---:|---:|---:|---:|
| **Inception** (GDD, geometry, backlog) | 6% | 0.16 | 12.5% | 0.63 |
| **Elaboration** (Core engine, involutions, WASM ABI) | 24% | 0.66 | 37.5% | 1.89 |
| **Construction** (SVG board, PeerJS PvP, TDD checks, mobile UI) | 58% | 1.58 | 37.5% | 1.89 |
| **Transition** (CI/CD, `gh-pages`, live verification) | 12% | 0.33 | 12.5% | 0.63 |
| **Total** | **100%** | **2.73** | **100%** | **5.04** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/tri-chess`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/tri-chess`](https://github.com/Mr-Kumar-Abhishek/tri-chess) (Public, `44 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.36 MB** (`372.5 KB`) |
| **Raw Brain On-Disk Footprint** | 1.07 MB (`1,090.9 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **26,529** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.21 KB/SLOC` (`14.8 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `8.47x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$11,944** (`10,15,220 INR`, `1.06 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.43% share)** | **$2** (`128 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 268.8 KB | 0.26 MB | 72.2% |
| Steps, Tasks & Messages | 101.8 KB | 0.10 MB | 27.3% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.3% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.2% |

<!-- END_BRAIN_DATA_ADDENDUM -->

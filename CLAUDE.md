# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project state

MÄTARA is an educational intelligence system ("Intelligent Learning and Mastery Measurement System"). It is a working vertical slice: one engine (Mathematics), one topic (equivalent fractions, grade 6), and a browser UI served by `matara-server`. Specs live in `docs/architecture/` and `docs/engines/`. Specify contracts and engine boundaries in docs before adding new engines or contracts.

## Commands

Rust Cargo workspace (edition 2024, resolver 3, MSRV 1.85, stable toolchain with rustfmt + clippy via `rust-toolchain.toml`).

```sh
cargo build                          # build all workspace members
cargo run -p matara-server           # serve the app at http://127.0.0.1:7878 (override with MATARA_ADDR)
cargo test                           # all tests
cargo test -p matara-core <name>     # single test (substring filter) in one crate
cargo clippy --workspace --all-targets -- -D warnings   # lint
cargo fmt --all --check
cargo fmt                            # format
```

No external crate dependencies; keep it that way unless clearly justified. Workspace lints forbid `unsafe_code`. MSRV 1.85 means no let-chains (`if let … && …`). Member crates opt in with `[lints] workspace = true` and inherit `version/edition/license/rust-version` via `.workspace = true` — new crates must do the same and be added to `members` in the root `Cargo.toml`. Release profile uses `panic = "abort"`.

## Layout

- `core/matara-core` — `contracts` (five contracts, `Engine: Send` trait, `WorkflowStage`), `registry` (`EngineRegistry`, capability-checked `route`), `value` (`Value` JSON-like tree used by `ResponseBody::Data`), `session` (`LearningCoordinator` + `protocol` capability names). Spec: `docs/architecture/engine-contracts.md`.
- `engines/mathematics` — the Mathematics Engine. All pedagogy lives here: `topic.rs` (objectives, misconceptions, lesson, curriculum reference), `items.rs` (assessments, practice generator, answer evaluation), `fraction.rs` (misconception diagnosis), `learner.rs` (per-session state machine, adaptation, mastery report). Spec: `docs/engines/mathematics.md`.
- `apps/matara-server` — std-only HTTP server (`http.rs`), API routes (`app.rs`), and `web/` (vanilla JS/CSS embedded via `include_str!`). The frontend only renders engine-provided screens; it must never contain answers or teaching logic.
- Planned top-level dirs not yet created: `shared-services/`, `curriculum/`, `learning-materials/`, `student-learning/`, `integrations/`, `infrastructure/`.

## Architecture (from `docs/architecture/`)

Three layers, with one central rule: **educational reasoning belongs only to specialized engines.**

- **Core coordination layer** — engine registry, request routing, shared workflow coordination, contract enforcement. Must not contain subject-specific logic.
- **Specialized engines** (Mathematics, Language, Natural Sciences, Social Sciences, Technology; more may be added) — each owns its knowledge model, pedagogy, assessment, and mastery criteria. Engines need not share internal structure and must not depend on each other's internals; cross-engine communication goes through the platform via contracts.
- **Shared technical services** (source, evidence, version management, validation, data exchange) — must stay educationally neutral.

A shared general workflow (request → curriculum/source analysis → domain interpretation → strategy → learning experience → practice/feedback → assessment → mastery evaluation → gap loop or record mastery) coordinates engines, but engines may combine, repeat, or add stages.

Other invariants: curriculum and learning materials are external, configurable inputs (never hardcoded in app logic); mastery claims must be traceable to evidence and learning objectives; the student-record system stores engine mastery decisions without redefining them; generated content must distinguish official requirements, source-derived info, and AI-generated material.

### Engine contracts

The contract system has **five** contracts: Engine Identity, Engine Capabilities, Request and Response, Evidence and Assessment, Mastery Result. These are implemented in `core/matara-core/src/contracts.rs`. Contracts validate structure only (identifiers, non-empty text, `Mastered` requires evidence) and never encode subject logic or a specific curriculum (objective/evidence refs are opaque strings). Keep `engine-contracts.md` in sync when changing contract types; add fields only when a real engine needs them.

### Request flow

Browser → `app.rs` route → `LearningCoordinator` → `EngineRegistry::route` → engine `handle` → `Data(Value)` screen → JSON. The coordinator is pedagogically neutral; it only stores the engine's report when a screen has `"complete": true`. Engine tests reach internal learner state by registering a `Shared(Arc<MathematicsEngine>)` wrapper; every request still goes through the coordinator.

ADRs live in `docs/architecture/decisions/` (ADR-0001: Rust + Cargo workspace).

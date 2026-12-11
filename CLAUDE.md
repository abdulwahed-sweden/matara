# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project state

MÄTARA is an educational intelligence system ("Intelligent Learning and Mastery Measurement System") in the **architecture-first** phase. The Rust code is a minimal skeleton; most of the substance lives in `docs/architecture/`. The project's stated rule is that contracts and engine boundaries are specified and approved in docs *before* code is written — don't implement engines or contracts ahead of their spec.

## Commands

Rust Cargo workspace (edition 2024, resolver 3, MSRV 1.85, stable toolchain with rustfmt + clippy via `rust-toolchain.toml`).

```sh
cargo build                          # build all workspace members
cargo run -p matara-server           # run the server entry point
cargo test                           # all tests
cargo test -p matara-core <name>     # single test (substring filter) in one crate
cargo clippy --all-targets           # lint (clippy::all = warn workspace-wide)
cargo fmt                            # format
```

Workspace lints forbid `unsafe_code`. Member crates opt in with `[lints] workspace = true` and inherit `version/edition/license/rust-version` via `.workspace = true` — new crates must do the same and be added to `members` in the root `Cargo.toml`. Release profile uses `panic = "abort"`.

## Layout

- `core/matara-core` — core contracts and coordination primitives (currently just `PRODUCT_NAME`).
- `apps/matara-server` — binary entry point depending on `matara-core`.
- README lists planned top-level dirs not yet created: `engines/`, `shared-services/`, `curriculum/`, `learning-materials/`, `student-learning/`, `integrations/`, `infrastructure/`.

## Architecture (from `docs/architecture/`)

Three layers, with one central rule: **educational reasoning belongs only to specialized engines.**

- **Core coordination layer** — engine registry, request routing, shared workflow coordination, contract enforcement. Must not contain subject-specific logic.
- **Specialized engines** (Mathematics, Language, Natural Sciences, Social Sciences, Technology; more may be added) — each owns its knowledge model, pedagogy, assessment, and mastery criteria. Engines need not share internal structure and must not depend on each other's internals; cross-engine communication goes through the platform via contracts.
- **Shared technical services** (source, evidence, version management, validation, data exchange) — must stay educationally neutral.

A shared general workflow (request → curriculum/source analysis → domain interpretation → strategy → learning experience → practice/feedback → assessment → mastery evaluation → gap loop or record mastery) coordinates engines, but engines may combine, repeat, or add stages.

Other invariants: curriculum and learning materials are external, configurable inputs (never hardcoded in app logic); mastery claims must be traceable to evidence and learning objectives; the student-record system stores engine mastery decisions without redefining them; generated content must distinguish official requirements, source-derived info, and AI-generated material.

### Engine contracts

`engine-architecture.md` lists eight contract categories. The newer draft `engine-contracts.md` deliberately simplifies this to **five**: Engine Identity, Engine Capabilities, Request and Response, Evidence and Assessment, Mastery Result. The next planned step is translating these into simple Rust structs/traits in `matara-core`, starting with minimal fields and avoiding premature abstraction — prefer the five-contract, minimal approach.

ADRs live in `docs/architecture/decisions/` (ADR-0001: Rust + Cargo workspace).

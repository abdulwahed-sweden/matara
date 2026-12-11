# MÄTARA

**An Intelligent Learning and Mastery Measurement System**

## Vision

MÄTARA is a modular educational intelligence system designed to
connect curriculum requirements, learning materials, specialized
subject intelligence, assessment, and student mastery.

Its purpose is to help learners develop genuine understanding
and measurable mastery of knowledge and skills.

## Mission

To build an extensible system that:

- Analyzes educational requirements.
- Organizes knowledge and learning objectives.
- Generates appropriate learning experiences.
- Connects instruction, practice, and assessment.
- Measures student understanding and mastery.
- Tracks learning progress through evidence.

## Architectural Philosophy

MÄTARA is built around independent specialized engines.

Each engine owns its subject-specific educational reasoning,
learning methodology, and assessment logic.

Shared services provide common technical capabilities.
They do not replace or centralize the educational intelligence
of specialized engines.

## Core Principles

- Independent specialized intelligence.
- Curriculum alignment.
- Evidence-based assessment.
- Instruction-to-assessment consistency.
- Measurable learning mastery.
- Traceability and transparency.
- Security and reliability.
- Modularity and extensibility.

## Run the Prototype

Requirements: a Rust toolchain (stable, 1.85 or newer). No database, API key, or other setup is needed.

```sh
cargo run -p matara-server
```

Then open <http://127.0.0.1:7878> in a browser. To use another address, set `MATARA_ADDR`, for example `MATARA_ADDR=127.0.0.1:8080 cargo run -p matara-server`.

A sample student profile (Sara, grade 6, Mathematics, *Likvärdiga bråk*) is prefilled. A session runs through these steps:

1. Start learning. You take an initial assessment of 10 questions.
2. Read the summary, then the personalized lesson. Sections marked *Fokus för dig* follow from your answers.
3. Practice. Wrong answers get an explanation, the likely misconception, and a hint. You can try again; the solution appears after the third attempt. The engine chooses the next exercise from your errors.
4. Take the final assessment of 10 new questions.
5. Read the mastery report, then open *Översikt* (dashboard) to see before and after. From there you can continue or repeat.

Use the language switch (Svenska / العربية) at any time.

### Tests

```sh
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The tests include complete simulated student journeys through the engine and over real HTTP.

## Technology Foundation

- Rust, Cargo workspace. No external crate dependencies.
- A small HTTP server built on the standard library, and a vanilla HTML/CSS/JavaScript interface embedded in the binary.

## Project Structure

Currently present: `apps/`, `core/`, `engines/`, `docs/`. The remaining directories are planned.

- `apps/` — Application entry points.
- `core/` — Core contracts and technical coordination.
- `engines/` — Specialized educational engines.
- `shared-services/` — Reusable technical services.
- `curriculum/` — Curriculum structures and objectives.
- `learning-materials/` — Textbooks and learning resources.
- `student-learning/` — Student learning records and mastery.
- `integrations/` — External integrations.
- `infrastructure/` — Technical infrastructure.
- `docs/` — Architecture and technical documentation.

## Project Status

Early foundation and architecture development.

Working prototype with one subject and one topic.

**Implemented:**

- Shared engine contracts, the engine registry, and a learning session coordinator in `core/matara-core` (see [Engine Contracts](docs/architecture/engine-contracts.md)).
- The Mathematics Engine in `engines/mathematics` (see [Mathematics Engine](docs/engines/mathematics.md)). For *equivalent fractions, grade 6* it provides:
  - initial assessment;
  - personalized lesson;
  - adaptive practice with misconception diagnosis and hints;
  - final assessment;
  - an evidence-based mastery report.
- A local web interface in Swedish and Arabic, served by `apps/matara-server`.

All teaching and assessment logic is rule-based and runs locally. No AI model is used. The topic, lesson, and report show a verified excerpt from Skolverket’s Lgr22 syllabus and the Mathematics Engine’s interpretation for each objective. Skolverket has not reviewed the mappings or learning content.

**Not yet implemented:**

- Other topics and subjects.
- Persistent storage. Sessions are kept in memory until the server stops.
- AI-generated content.
- Integrations.

## License

MIT

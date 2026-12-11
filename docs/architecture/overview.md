# System Architecture

## 1. Application Layer

Provides application entry points and external interfaces.

## 2. Core Layer

Defines shared domain contracts, system identity, and technical
coordination.

The core does not make subject-specific educational decisions.

## 3. Specialized Engines

Each engine independently manages its subject-specific:

- Knowledge models
- Learning sequences
- Instructional methods
- Practice generation
- Assessment design
- Mastery measurement

## 4. Shared Services

Provides reusable technical capabilities:

- Source management
- Evidence management
- Quality control
- Version management
- Data exchange
- Validation

## 5. Curriculum Domain

Manages curriculum structures, standards, objectives, and mappings.

Curriculum-specific information must remain configurable data.

## 6. Learning Materials Domain

Manages textbook references, material mappings, teacher assignments,
and classroom context.

## 7. Student Learning Domain

Manages student learning records, mastery evidence, and progress.

## 8. Integrations

Connects authorized external sources and services.

## Architectural Rule

Specialized engines retain ownership of their educational logic.
Shared infrastructure must not become a centralized educational brain.

# MÄTARA System Architecture

## 1. Architectural Model

MÄTARA follows a modular architecture built around independent
specialized educational engines.

The system does not rely on a centralized educational brain.
Each engine owns its subject-specific educational intelligence.

## 2. Application Layer

Provides the entry points through which students, administrators,
and authorized external systems interact with MÄTARA.

## 3. Core Layer

Provides shared technical foundations:

- System identity
- Shared contracts
- Component coordination
- Configuration
- Access boundaries

The core must not own subject-specific educational reasoning.

## 4. Specialized Engine Layer

Each specialized engine independently manages its educational domain.

Responsibilities may include:

- Knowledge representation
- Learning objective analysis
- Learning sequence design
- Instructional methodology
- Practice generation
- Assessment design
- Mastery measurement
- Subject-specific quality validation

Engine boundaries must be defined before implementation.

## 5. Shared Services Layer

Provides reusable technical capabilities:

- Source management
- Evidence management
- Quality control
- Version management
- Data exchange
- Validation

Shared services support engines without controlling their
educational decisions.

## 6. Curriculum Domain

Manages:

- Curriculum profiles
- Official standards
- Learning objectives
- Competency requirements
- Curriculum mappings

Curriculum content must remain configurable and separate
from application logic.

## 7. Learning Materials Domain

Manages:

- Textbook identification
- Textbook and curriculum mapping
- Learning resources
- Teacher assignments
- Classroom context

Educational materials are references and learning resources.
They do not replace official curriculum requirements.

## 8. Student Learning Domain

Manages:

- Student learning profiles
- Learning history
- Assessment records
- Mastery evidence
- Progress tracking

Student records must be traceable and protected.

## 9. Integration Layer

Connects authorized external sources, educational resources,
and supporting services.

External integrations must respect access permissions,
source reliability, and applicable usage rights.

## 10. Infrastructure Layer

Provides technical foundations such as:

- Data persistence
- Security
- Logging
- Monitoring
- System reliability

## 11. Architectural Principles

- Specialized engines own their educational logic.
- Shared services must remain educationally neutral.
- Curriculum requirements must be traceable.
- Learning activities and assessments must be aligned.
- Mastery claims must be supported by evidence.
- External sources must be identifiable and verifiable.
- Components must communicate through explicit contracts.
- New domains must be added without destabilizing existing ones.

## 12. Current Scope

The current development phase focuses on architecture,
foundational contracts, and the Rust workspace.

Subject engines and educational integrations will be
specified before implementation.

# MÄTARA Engine Architecture

**Specialized Intelligence with a Shared General Workflow**

**Status:** Accepted. The engine contracts, registry, session coordinator, and Mathematics Engine are implemented.  
**Version:** 1.1  
**Project:** MÄTARA — An Intelligent Learning and Mastery Measurement System

---

## 1. Architectural Vision

MÄTARA is designed as a modular educational intelligence system built around independent, specialized subject engines.

Each engine is responsible for understanding and processing its own educational domain. It maintains its own knowledge representation, reasoning methods, learning strategies, instructional logic, assessment methodologies, and mastery evaluation mechanisms.

The system adopts a shared general workflow to coordinate the progression of educational tasks across engines without centralizing or replacing their specialized intelligence.

This architecture establishes two fundamental principles:

1. **Specialized Independence:** Each engine owns its domain-specific educational intelligence and decisions.
2. **Shared General Workflow:** All engines participate in a common operational lifecycle and communicate through explicit, standardized contracts.

The shared workflow coordinates the process. The specialized engines determine the educational reasoning.

## 2. Architectural Model

MÄTARA consists of three primary architectural layers:

- Core Coordination Layer
- Specialized Engine Layer
- Shared Technical Services Layer

These layers cooperate through clearly defined interfaces and responsibilities.

### 2.1 High-Level Architecture

```mermaid
flowchart TB
    A["MÄTARA Platform"] --> B["Core Coordination Layer"]

    B --> C["Engine Gateway"]
    B --> D["Engine Registry"]
    B --> E["Shared Workflow Coordinator"]
    B --> F["Engine Contracts"]

    C --> G["Specialized Engine Layer"]
    D --> G
    E --> G
    F --> G

    G --> M["Mathematics Engine"]
    G --> L["Language Engine"]
    G --> N["Natural Sciences Engine"]
    G --> S["Social Sciences Engine"]
    G --> T["Technology Engine"]

    G --> H["Shared Technical Services"]

    H --> H1["Source Management"]
    H --> H2["Evidence Management"]
    H --> H3["Version Management"]
    H --> H4["Validation"]
    H --> H5["Data Exchange"]

    G --> R["Engine Results"]
    R --> P["Student Learning Records"]
```

### 2.2 Core Coordination Layer

The Core Coordination Layer provides the technical coordination required for the platform to operate.

Its responsibilities include:

- Engine discovery and registration.
- Request routing.
- Workflow coordination.
- Interface and contract enforcement.
- System configuration.
- Access control and permissions.
- Communication between platform components.

Engine registration and request routing are implemented by the Engine Registry (`EngineRegistry` in `core/matara-core`). It registers engines under unique ids and routes each request to the named engine, answering `Unsupported` itself when that engine has not declared the requested capability. It inspects only identity and capabilities, never request content. See [Engine Contracts](engine-contracts.md#6-engine-registry-and-routing).

The Core must not own subject-specific educational reasoning.

It must not dictate how mathematics is taught, how language comprehension is evaluated, or how scientific reasoning is measured.

### 2.3 Specialized Engine Layer

The Specialized Engine Layer contains the independent educational intelligence of MÄTARA.

Each engine is responsible for its own domain and must be capable of making educational decisions within its defined scope.

An engine may use its own internal components, reasoning processes, data models, algorithms, and evaluation strategies.

The internal architecture of one engine does not have to replicate the internal architecture of another.

### 2.4 Shared Technical Services Layer

Shared Technical Services provide reusable technical capabilities.

They support all engines without taking ownership of their educational reasoning.

Core services may include:

- Source Management
- Evidence Management
- Version Management
- Data Exchange
- Technical Validation
- Quality and Integrity Controls

These services provide infrastructure and common capabilities, not a centralized educational decision-making system.

---

## 3. Specialized Engine Architecture

Each engine represents an independent educational intelligence domain.

The following engines establish the initial architectural model. Their exact internal boundaries and capabilities will be refined through individual engine specifications.

### 3.1 Mathematics Engine

**Domain:** Mathematical knowledge, reasoning, and problem-solving.

Potential internal capabilities:

- Mathematical Knowledge Representation
- Mathematical Concepts and Relationships
- Mathematical Reasoning
- Calculation and Numerical Operations
- Problem-Solving Intelligence
- Mathematical Representation
- Error Detection and Analysis
- Mathematical Assessment
- Mathematical Mastery Evaluation

The Mathematics Engine must understand mathematical relationships, solution processes, alternative methods, and the reasoning behind student responses.

Its assessment logic must be capable of examining more than the final numerical answer.

### 3.2 Language Engine

**Domain:** Language knowledge, comprehension, and communication.

Potential internal capabilities:

- Language Knowledge Representation
- Reading Intelligence
- Reading Comprehension
- Vocabulary Intelligence
- Grammar and Language Structure
- Writing Intelligence
- Listening Comprehension
- Speaking and Communication
- Language Assessment
- Language Mastery Evaluation

The Language Engine must account for the different dimensions of language proficiency.

Reading comprehension, written expression, vocabulary development, listening, and speaking require distinct forms of analysis and assessment.

### 3.3 Natural Sciences Engine

**Domain:** Scientific knowledge, investigation, and evidence-based reasoning.

Potential internal capabilities:

- Scientific Knowledge Representation
- Scientific Concepts and Relationships
- Observation Intelligence
- Hypothesis Formation
- Experimental Reasoning
- Variables and Measurements
- Data Interpretation
- Evidence-Based Reasoning
- Scientific Assessment
- Scientific Mastery Evaluation

The Natural Sciences Engine must understand the relationship between scientific concepts, observations, experiments, evidence, and conclusions.

### 3.4 Social Sciences Engine

**Domain:** Historical, geographical, societal, and civic understanding.

Potential internal capabilities:

- Social Knowledge Representation
- Historical Reasoning
- Geographic Reasoning
- Society and Civic Understanding
- Source Criticism
- Perspective Analysis
- Cause and Consequence Analysis
- Contextual Interpretation
- Social Sciences Assessment
- Social Sciences Mastery Evaluation

The Social Sciences Engine must account for historical context, geographical relationships, source reliability, different perspectives, and the interpretation of social developments.

### 3.5 Technology Engine

**Domain:** Technological knowledge, systems, design, and practical problem-solving.

Potential internal capabilities:

- Technological Knowledge Representation
- Systems Thinking
- Design Intelligence
- Construction and Development
- Technical Problem-Solving
- Materials and Functions
- Digital and Technical Understanding
- Design Evaluation
- Technology Assessment
- Technology Mastery Evaluation

The Technology Engine must be capable of evaluating design decisions, functional relationships, technical solutions, and the reasoning behind practical outcomes.

### 3.6 Engine Extensibility

The initial engine list is not an exhaustive definition of every possible educational domain.

Additional engines may be introduced when a domain has sufficiently distinct knowledge structures, learning methodologies, reasoning requirements, and assessment needs.

Potential future domains include:

- Arts and Creative Expression
- Music
- Physical Education and Movement
- Home Economics
- Other specialized educational domains

The decision to create a separate engine must be based on genuine domain-specific requirements rather than organizational convenience.

---

## 4. Specialized Independence Model

Each engine owns its internal educational intelligence.

This means that an engine independently determines:

1. How knowledge in its domain is represented.
2. How educational requirements are interpreted.
3. How learning objectives are analyzed.
4. How learning progression is structured.
5. How instructional strategies are selected.
6. How learning activities are generated.
7. How practice and feedback are designed.
8. How student responses are interpreted.
9. How assessments are constructed.
10. How mastery is evaluated and justified.

These responsibilities describe possible capabilities, not mandatory identical modules.

An engine may combine, separate, or introduce internal components according to the actual needs of its educational domain.

**Architectural rule:** No shared platform component may override the specialized educational reasoning of an engine.

---

## 5. Shared General Workflow

Although engines maintain independent educational intelligence, MÄTARA provides a shared general workflow for coordinating educational tasks.

This workflow establishes a common operational lifecycle.

It does not impose identical internal algorithms or pedagogical methodologies.

### 5.1 General Workflow Lifecycle

```mermaid
flowchart TD
    A["Educational Request"] --> B["Curriculum and Source Analysis"]
    B --> C["Domain Knowledge Interpretation"]
    C --> D["Learning Strategy Selection"]
    D --> E["Learning Experience Generation"]
    E --> F["Practice and Feedback"]
    F --> G["Assessment"]
    G --> H["Mastery Evaluation"]

    H --> I{"Evidence Sufficient?"}

    I -->|"No"| J["Identify Learning Gaps"]
    J --> D

    I -->|"Yes"| K["Record Verified Mastery"]
    K --> L["Update Student Learning Records"]
```

### 5.2 Workflow Stages

**Stage 1 — Educational Request**

The system receives an educational task and identifies the relevant engine and required capabilities.

**Stage 2 — Curriculum and Source Analysis**

The responsible engine analyzes the relevant educational requirements and available sources.

It must preserve traceability between educational outputs and their supporting references.

**Stage 3 — Domain Knowledge Interpretation**

The specialized engine interprets the requirements using its own knowledge model and domain-specific reasoning.

**Stage 4 — Learning Strategy Selection**

The engine determines an appropriate learning strategy based on the domain, objectives, and available student evidence.

**Stage 5 — Learning Experience Generation**

The engine generates appropriate learning explanations, educational materials, and learning experiences.

**Stage 6 — Practice and Feedback**

The engine generates exercises and practice activities, analyzes student responses, and provides relevant feedback.

**Stage 7 — Assessment**

The engine evaluates student understanding through assessment methods appropriate to the educational domain.

**Stage 8 — Mastery Evaluation**

The engine evaluates the available evidence and determines whether the required learning objectives have been sufficiently demonstrated.

**Stage 9 — Learning Gap Analysis**

When the evidence is insufficient, the engine identifies relevant learning gaps and determines the appropriate next learning action.

**Stage 10 — Student Learning Record**

Verified results and supporting evidence are made available to the student learning record system.

### 5.3 Workflow Flexibility

The shared workflow is a general coordination model, not a rigid sequence that every engine must follow identically.

An engine may:

- Combine multiple stages.
- Repeat a stage when additional reasoning is required.
- Introduce domain-specific stages.
- Use alternative learning and assessment sequences.
- Apply different mastery criteria.
- Request additional evidence before making a decision.

The workflow must support these variations without requiring changes to the fundamental platform architecture.

---

## 6. Shared Engine Contracts

Independent engines require a common communication foundation.

MÄTARA therefore defines shared contracts that standardize communication without standardizing internal educational intelligence.

The contract system is deliberately small. It consists of five contracts, implemented in `core/matara-core` (`matara_core::contracts`):

| Contract                | Responsibility                                                          |
| ----------------------- | ----------------------------------------------------------------------- |
| Engine Identity         | Identifies an engine, its version, and its educational domain.          |
| Engine Capabilities     | Declares the operations an engine supports.                             |
| Request and Response    | Carries tasks to an engine and returns correlated results with status.  |
| Evidence and Assessment | Exchanges assessment outcomes, feedback, and evidence references.       |
| Mastery Result          | Reports mastery decisions with evidence, learning gaps, and next steps. |

Workflow interaction is covered by an optional workflow stage on each request rather than a separate contract. Input and output structures are covered by Request and Response.

The specification of each contract is in [Engine Contracts](engine-contracts.md).

Contracts must define communication boundaries, not internal implementation details.

An engine remains free to use its own internal data models and algorithms, provided it can translate relevant information into the agreed external contracts.

---

## 7. Engine Independence and Communication Rules

The following rules govern interaction between engines and platform components.

### 7.1 Ownership Rules

- Each engine owns its domain-specific knowledge model.
- Each engine owns its educational reasoning.
- Each engine owns its instructional methodology.
- Each engine owns its assessment logic.
- Each engine owns its mastery evaluation criteria.
- Shared services must not make subject-specific educational decisions.

### 7.2 Communication Rules

- Engines communicate through explicit contracts.
- Internal implementation details remain private to each engine.
- Engine outputs must be structured and traceable.
- Cross-engine communication must be explicit and controlled.
- The Core coordinates requests but does not replace engine reasoning.

### 7.3 Extensibility Rules

- New engines must be registerable without redesigning the entire platform.
- Existing engines must remain independent when new engines are introduced.
- Shared contracts must evolve through controlled versioning.
- Changes to one engine must not unnecessarily destabilize other engines.

### 7.4 Evidence and Traceability Rules

- Educational conclusions must be supported by identifiable evidence.
- Assessment results must retain their relationship to the relevant learning objectives.
- Mastery claims must include sufficient supporting evidence.
- Source references and relevant versions must remain traceable.
- Unverified conclusions must not be presented as confirmed mastery.

---

## 8. Curriculum and Learning Materials Integration

Curriculum requirements and learning materials are external educational inputs to the specialized engines.

They must not be embedded permanently into the platform's core application logic.

### 8.1 Curriculum Domain

The curriculum domain provides structured access to:

- Curriculum Profiles
- Official Standards
- Learning Objectives
- Competency Requirements
- Curriculum Mappings

Curriculum profiles allow MÄTARA to support different educational systems without changing the fundamental architecture.

### 8.2 Learning Materials Domain

Learning materials may include:

- Textbook Registries
- Textbook and Curriculum Mappings
- Educational Resources
- Teacher Assignments
- Classroom Context

Textbooks and other educational resources serve as learning references.

They do not replace official curriculum requirements, and the architecture must not depend on a single textbook or publisher.

### 8.3 Source Integrity

External sources must be identifiable, traceable, and handled according to their access permissions and applicable usage rights.

Generated educational content must distinguish between official requirements, source-derived information, and AI-generated explanations or activities.

---

## 9. Student Learning and Mastery Records

The student learning domain maintains records of learning progress and verified evidence.

Potential records include:

- Student Learning Profiles
- Learning History
- Learning Objectives
- Practice Records
- Assessment Results
- Mastery Evidence
- Progress Tracking

The specialized engine evaluates mastery within its own domain.

The student learning system stores and organizes the resulting information.

It must not independently redefine the mastery criteria established by the responsible engine.

Student records must support traceability, privacy, security, and controlled access.

---

## 10. Quality, Validation, and Reliability

Quality assurance is required across the platform and within every specialized engine.

### Platform-Level Validation

Shared technical validation may verify:

- Contract compliance.
- Data structure integrity.
- Required metadata.
- Source references.
- Version compatibility.
- Evidence structure.
- Communication integrity.

### Engine-Level Educational Validation

Each specialized engine remains responsible for validating educational quality within its own domain.

Examples include:

- Mathematical correctness.
- Linguistic accuracy.
- Scientific validity.
- Historical and geographical interpretation.
- Technical feasibility.

Platform-level validation must not replace domain-specific educational validation.

---

## 11. Architectural Decision: Specialized Independence with a Shared General Workflow

**Decision:** Adopt a hybrid architecture combining independent specialized educational intelligence with a shared general operational workflow.

### Rationale

Complete independence without a shared operational model would make coordination, traceability, and consistent communication more difficult.

Conversely, a centralized educational workflow with fixed internal logic would limit the ability of specialized engines to apply appropriate domain-specific methodologies.

The selected architecture balances both requirements.

### Consequences

- Every engine maintains its own educational intelligence.
- The platform provides a common operational lifecycle.
- Shared contracts enable structured communication.
- Engines may customize their internal workflows.
- Shared services remain educationally neutral.
- New domains can be introduced without centralizing educational reasoning.

---

## 12. Implementation Boundaries

This document defines the architectural direction, not the complete implementation specification.

The following elements must be designed and approved before implementing individual engines:

1. Engine lifecycle model.
2. Shared workflow orchestration boundaries.
3. Cross-engine communication rules.
4. Versioning and compatibility strategy.
5. Engine-specific internal architecture.
6. Security and permission boundaries.

The basic contract structures, the engine registry, and the learning session coordinator are implemented; see [Engine Contracts](engine-contracts.md).

The first specialized engine, the [Mathematics Engine](../engines/mathematics.md), is implemented for one topic. It follows the shared workflow with its own stages: initial assessment, lesson, adaptive practice, final assessment, and mastery report. All of its educational logic lives in its own crate.

No specialized engine should be implemented until its responsibilities, interfaces, internal structure, and relationship with the shared workflow have been sufficiently specified.

---

## 13. Architectural Principles Summary

MÄTARA is built on the following principles:

1. Independent specialized educational intelligence.
2. Shared general workflow coordination.
3. Domain-specific knowledge representation.
4. Domain-specific learning and assessment methodologies.
5. Explicit and versioned communication contracts.
6. Educationally neutral shared technical services.
7. Curriculum alignment and source traceability.
8. Evidence-based assessment and mastery.
9. Separation of platform coordination from educational reasoning.
10. Extensibility without architectural centralization.

**Final Architectural Statement**

MÄTARA is a coordinated ecosystem of independent educational intelligence engines.

Its shared platform provides the infrastructure, contracts, and general workflow required for collaboration, while each specialized engine retains full responsibility for the educational reasoning, learning methodologies, assessment processes, and mastery decisions within its own domain.

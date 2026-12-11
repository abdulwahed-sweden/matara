# MÄTARA Engine Contracts

**Simple Communication Standards for Specialized Engines**

**Status:** Implemented (`core/matara-core/src/contracts.rs`, `registry.rs`, `session.rs`, `value.rs`)  
**Version:** 1.3

## 1. Purpose

MÄTARA consists of independent specialized educational engines coordinated through a shared general workflow. See [Engine Architecture](engine-architecture.md).

Engine Contracts define how these engines communicate with the platform and exchange information.

They make it possible for all engines to work together without using the same internal structure, educational methods, or reasoning processes.

The contract system is kept simple, clear, and easy to extend.

## 2. Core Principles

1. Each engine maintains its own educational intelligence.
2. All engines follow a small set of common communication rules.
3. Engines can use different internal methods and structures.
4. Shared contracts define exchanged information, not internal implementation.
5. New requirements are added only when they become necessary.

The contracts enforce **structural** validity only. They never contain subject-specific reasoning, assessment algorithms, or mastery criteria.

## 3. Common Conventions

**Identifiers.** `EngineId` and `Capability` are machine identifiers matching `[a-z][a-z0-9_-]*`, for example `mathematics` or `evaluate-response`.

**References.** `ObjectiveRef` and `EvidenceRef` are opaque, non-empty strings. The core does not interpret them, so no national curriculum, standard, textbook, or publisher is built into the contracts. Curriculum and evidence systems define their own reference formats.

**Text.** Required text fields are trimmed, and empty or whitespace-only values are rejected.

**Errors.** Invalid values are rejected at construction with a `ContractError`:

| Error                    | Cause                                                  |
| ------------------------ | ------------------------------------------------------ |
| `EmptyField`             | A required text field or identifier is empty.          |
| `InvalidIdentifier`      | An identifier does not match `[a-z][a-z0-9_-]*`.       |
| `MasteryWithoutEvidence` | A `Mastered` result references no supporting evidence. |

Contract structs keep their fields private and expose read-only accessors, so a value that has been constructed is always valid.

**Structured data.** `Value` (`matara_core::value`) is a small JSON-like tree (null, bool, integer, text, list, map) with a `to_json` serializer. Engines use it for content the contracts do not model, such as lessons, items, and reports. `Value` has no subject semantics. `Assessment` and `MasteryResult` convert to `Value` for transport.

## 4. The Five Contracts

### 4.1 Engine Identity

`EngineIdentity` identifies an engine:

| Field     | Type      | Rule                           |
| --------- | --------- | ------------------------------ |
| `id`      | `EngineId` | Unique identifier.            |
| `name`    | text      | Display name, required.        |
| `version` | `Version` | `major.minor.patch`.           |
| `domain`  | text      | Educational domain, required.  |

The domain is free text rather than a fixed list, so new educational domains need no change to the core.

Example:

```text
id: mathematics
name: Mathematics Engine
version: 1.0.0
domain: Mathematics
```

### 4.2 Engine Capabilities

`EngineCapabilities` is the set of `Capability` identifiers an engine declares, for example `generate-practice` or `evaluate-response`.

There is no fixed list of capabilities. Each engine declares only what it actually supports, and different engines may declare different capabilities. Duplicate declarations are merged.

The platform uses `supports(&capability)` to decide whether a request can be routed to an engine.

### 4.3 Request and Response

**`EngineRequest`** asks one engine to perform one capability:

| Field        | Type                    | Purpose                                         |
| ------------ | ----------------------- | ----------------------------------------------- |
| `id`         | `RequestId`             | Caller-assigned identifier for correlation.     |
| `engine`     | `EngineId`              | The receiving engine.                           |
| `capability` | `Capability`            | The requested operation.                        |
| `stage`      | `Option<WorkflowStage>` | Optional position in the shared workflow.       |
| `objectives` | `Vec<ObjectiveRef>`     | Learning objectives the request concerns.       |
| `parameters` | `Parameters`            | Engine-defined key/value data (non-empty keys). |

**`EngineResponse`** answers a request. It can only be created from the request it answers, so its `request_id` and `engine` always match the request. Its `status` is one of:

| Status                    | Meaning                                                     |
| ------------------------- | ----------------------------------------------------------- |
| `Completed(ResponseBody)` | The engine completed the request.                           |
| `Unsupported`             | The engine does not support the requested capability.      |
| `Failed(reason)`          | The engine could not complete it (reason required).         |

A `ResponseBody` is an `Assessment`, a `MasteryResult`, or engine-defined `Data(Value)`, such as a generated activity.

The internal processing remains entirely the responsibility of the receiving engine.

### 4.4 Evidence and Assessment

`Assessment` records an engine's assessment of one student submission:

| Field        | Type                | Purpose                                           |
| ------------ | ------------------- | ------------------------------------------------- |
| `objective`  | `ObjectiveRef`      | The learning objective assessed.                  |
| `submission` | `EvidenceRef`       | The student response or submitted work.           |
| `outcome`    | `AssessmentOutcome` | `Met`, `PartiallyMet`, `NotMet`, `Inconclusive`.  |
| `feedback`   | `Option<text>`      | Feedback for the student; non-empty if present.   |
| `evidence`   | `Vec<EvidenceRef>`  | Supporting evidence beyond the submission itself. |

How the outcome is determined is decided by the engine. Mathematical reasoning and language comprehension, for example, require different evaluation methods.

### 4.5 Mastery Result

`MasteryResult` reports an engine's mastery decision for one learning objective:

| Field         | Type               | Purpose                                                          |
| ------------- | ------------------ | ---------------------------------------------------------------- |
| `objective`   | `ObjectiveRef`     | The learning objective evaluated.                                |
| `status`      | `MasteryStatus`    | `Mastered`, `Developing`, `NotMastered`, `InsufficientEvidence`. |
| `evidence`    | `Vec<EvidenceRef>` | Evidence supporting the decision.                                |
| `gaps`        | `Vec<text>`        | Identified learning gaps.                                        |
| `next_action` | `Option<text>`     | Recommended next learning action.                                |

A `Mastered` result must reference at least one piece of evidence, so unverified conclusions cannot be reported as confirmed mastery. This is the only rule the contract applies. The mastery criteria themselves belong to the engine.

The platform stores and organizes the result without changing the decision.

## 5. Engine Interface

Every engine exposes itself to the platform through the `Engine` trait:

```rust
pub trait Engine: Send {
    fn identity(&self) -> &EngineIdentity;
    fn capabilities(&self) -> &EngineCapabilities;
    fn handle(&self, request: &EngineRequest) -> EngineResponse;
}
```

An engine should return `Unsupported` for any capability it has not declared. Engines are `Send` so that the server can route requests from several threads.

## 6. Engine Registry and Routing

`EngineRegistry` (`matara_core::registry`) holds the registered engines and routes requests to them.

| Operation           | Behavior                                                                                      |
| ------------------- | --------------------------------------------------------------------------------------------- |
| `register(engine)`  | Registers an engine under its `EngineId`. Fails with `DuplicateEngine` and keeps the original. |
| `get(&id)`          | Returns the engine registered under `id`, if any.                                             |
| `identities()`      | Lists the identities of all registered engines, ordered by id.                                |
| `route(&request)`   | Sends a request to the engine named in `request.engine()`.                                    |

`route` follows three rules:

1. If no engine is registered under the requested id, it returns `Err(RegistryError::UnknownEngine)`. This is a routing error, not an engine response, so no response claims to come from an engine that does not exist.
2. If the engine has not declared the requested capability, it returns an `Unsupported` response **without calling the engine**.
3. Otherwise it returns the engine's own response from `handle`.

The registry checks only identity and declared capabilities. It never inspects request parameters or results, and it contains no educational logic.

## 7. Learning Sessions

`LearningCoordinator` (`matara_core::session`) is the shared general workflow for interactive student sessions. It:

- creates sessions for a `StudentProfile` (name 1–40 characters, grade 1–9; no account);
- routes every interaction through the `EngineRegistry` to the session's engine;
- stores the engine's mastery report unchanged once the engine reports the session complete.

It never chooses activities, judges answers, or evaluates mastery. Those decisions belong to the engine.

### Session Protocol

An engine that declares these capabilities can run student sessions (`session::protocol`):

| Capability          | Parameters                             | Engine returns                                   |
| ------------------- | -------------------------------------- | ------------------------------------------------ |
| `list-topics`       | none                                   | Topics the engine teaches                        |
| `start-session`     | `session`, `student`, `grade`, `topic` | The first activity                               |
| `current-activity`  | `session`                              | The current activity, without changing state     |
| `advance`           | `session`                              | The next activity after a non-question activity  |
| `submit-response`   | `session`, `item`, `answer`            | Feedback and the next activity                   |
| `mastery-report`    | `session`                              | The mastery report of a finished session         |

All results are `Data(Value)`. When an activity carries `"complete": true`, the coordinator fetches and stores the report. The protocol fixes only how sessions are driven. The content and the order of activities are entirely engine-defined.

The web app uses an additive presentation payload. Activities can supply
localized progress text and assessment metrics with their own labels. Question
items declare a response control (single selection, multiple selection, or
named input fields) and the separator used to encode multiple values into the
existing string response. Fraction layout is an optional presentation widget.
Reports can supply the same labeled metrics. The coordinator passes these
values through and the browser presents them without selecting a subject
workflow or interpreting a mastery result.

The current detailed report, lesson blocks, and feedback still reflect the
Mathematics prototype. A second subject should validate which of these shapes
can be shared and whether richer submissions or report sections need a
versioned contract.

## 8. Shared Workflow Integration

`WorkflowStage` names the ten stages of the shared general workflow:

1. Educational Request
2. Curriculum and Source Analysis
3. Domain Knowledge Interpretation
4. Learning Strategy Selection
5. Learning Experience Generation
6. Practice and Feedback
7. Assessment
8. Mastery Evaluation
9. Learning Gap Identification
10. Student Learning Record Update

A request may carry a stage as coordination context. The stage does not prescribe how the engine works: an engine may combine, repeat, or skip stages and add its own domain-specific steps.

No workflow orchestrator is implemented yet.

## 9. Communication Rules

- Every engine has a unique identity.
- Every engine declares its supported capabilities.
- Requests and responses use the contract types defined here.
- Results identify their relevant learning objectives.
- Assessment results carry their submission and supporting evidence.
- Mastery results are traceable to their evidence.
- Engines do not depend on another engine's internal implementation.

Engines communicate through the platform using these contracts. Direct engine-to-engine communication should be introduced only when a real requirement exists.

## 10. Platform Responsibilities

The platform provides engine registration and request routing (Section 6) and session coordination with in-memory result storage (Section 7). Persistent storage and cross-engine data exchange are not implemented yet.

None of these responsibilities may make educational decisions on behalf of specialized engines.

## 11. Current Scope and Limitations

**Implemented:**

- the five contracts, the `Engine` trait, `WorkflowStage`, and structural validation;
- the engine registry with capability-based routing;
- `Value` and JSON output;
- the learning coordinator and session protocol;
- one specialized engine, the [Mathematics Engine](../engines/mathematics.md);
- unit and end-to-end tests.

**Not yet implemented:**

- Engines for other subjects.
- Persistent storage. Sessions and reports live in memory.
- Engine unregistration or replacement. The registry is populated at startup and only grows.
- Parsing JSON input. Requests carry string parameters only.
- Contract version negotiation between the platform and engines.

Additional contracts, fields, and capabilities will be introduced only when actual engine development requires them. The architecture avoids unnecessary interfaces, duplicate data structures, premature complexity, and fixed internal structures shared by all engines.

Contract changes must be documented here and managed carefully to maintain compatibility.

**The objective is not to build the most complicated architecture. It is to build the simplest architecture that supports MÄTARA's educational goals and can grow without losing its structure.**

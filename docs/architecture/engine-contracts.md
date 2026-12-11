# MÄTARA Engine Contracts

**Simple Communication Standards for Specialized Engines**

**Status:** Proposed  
**Version:** 1.0

## 1. Purpose

MÄTARA consists of independent specialized educational engines coordinated through a shared general workflow.

Engine Contracts define how these engines communicate with the platform and exchange information.

Their purpose is to ensure that all engines can work together without forcing them to use the same internal structure, educational methods, or reasoning processes.

The initial contract system must remain simple, clear, and easy to extend.

## 2. Core Principles

The contract architecture follows five principles:

1. Each engine maintains its own educational intelligence.
2. All engines follow a small set of common communication rules.
3. Engines can use different internal methods and structures.
4. Shared contracts define exchanged information, not internal implementation.
5. New requirements should be added only when they become necessary.

## 3. Basic Engine Contracts

MÄTARA starts with five essential contracts.

### 3.1 Engine Identity

Defines the basic identity of an engine.

It includes:

- Engine name.
- Engine identifier.
- Engine version.
- Educational domain.

Example:

```text
Engine ID: mathematics
Name: Mathematics Engine
Version: 1.0
Domain: Mathematics
```

Every engine must have a unique identifier.

### 3.2 Engine Capabilities

Describes what an engine can do.

Examples:

- Analyze educational objectives.
- Generate learning activities.
- Create practice exercises.
- Evaluate student responses.
- Measure learning mastery.

Each engine declares only the capabilities it actually supports.

Different engines may have different capabilities.

### 3.3 Request and Response

Defines how the platform sends tasks to an engine and receives results.

**Request:**

Contains the task and the information required by the engine.

**Response:**

Contains the result, its status, and any relevant supporting information.

The internal processing remains entirely under the responsibility of the receiving engine.

### 3.4 Evidence and Assessment

Defines how engines exchange learning evidence and assessment results.

It may include:

- Learning objective.
- Student response or submitted work.
- Assessment result.
- Supporting evidence.
- Feedback.
- Evaluation status.

Each engine determines how to evaluate evidence according to its educational domain.

For example, mathematical reasoning and language comprehension require different evaluation methods.

### 3.5 Mastery Result

Defines how an engine reports its evaluation of student mastery.

A mastery result may contain:

- Learning objective.
- Mastery status.
- Supporting evidence.
- Identified learning gaps.
- Recommended next learning action.

The engine determines the mastery criteria and makes the educational decision.

The platform stores and organizes the result without changing that decision.

## 4. Shared Workflow Integration

All engines participate in the MÄTARA shared general workflow.

The workflow provides a common operational structure:

1. Receive an educational request.
2. Analyze relevant curriculum requirements and sources.
3. Interpret the knowledge within the engine's domain.
4. Select an appropriate learning strategy.
5. Generate a learning experience.
6. Provide practice and feedback.
7. Conduct an assessment.
8. Evaluate mastery.
9. Identify learning gaps when necessary.
10. Return the results to the platform.

This workflow does not require every engine to use identical internal steps.

An engine may combine stages, repeat them, or introduce additional domain-specific steps.

The shared workflow coordinates the process while the engine controls its educational decisions.

## 5. Communication Rules

All engines must follow these basic rules:

- Every engine must have a unique identity.
- Every engine must declare its supported capabilities.
- Requests and responses must follow the agreed communication format.
- Results must identify their relevant learning objectives.
- Assessment results must include sufficient supporting information.
- Mastery results must be traceable to their evidence.
- Engines must not depend on another engine's internal implementation.

Engines may communicate through the platform using these contracts.

Direct communication between engines should be introduced only when a real requirement exists.

## 6. Shared Technical Responsibilities

The platform provides common technical support, including:

- Engine registration.
- Request routing.
- Workflow coordination.
- Data exchange.
- Basic data validation.
- Result storage.

These services must not make educational decisions on behalf of specialized engines.

## 7. Simplicity and Future Development

The initial implementation should use only the five basic contracts defined in this document.

Additional contracts, fields, and capabilities may be introduced when required by actual engine development.

The architecture should avoid:

- Unnecessary interfaces.
- Duplicate data structures.
- Excessive abstraction.
- Premature complexity.
- Fixed internal structures shared by all engines.

Contract changes should be documented and managed carefully to maintain compatibility.

## 8. Implementation Scope

This document defines the initial communication architecture.

It does not define the complete technical implementation.

The next development stage will translate these contracts into simple Rust structures and interfaces.

Implementation should begin with the minimum required fields and expand only when practical requirements become clear.

## 9. Final Architectural Decision

MÄTARA adopts a lightweight shared contract system based on five essential areas:

1. Engine Identity
2. Engine Capabilities
3. Request and Response
4. Evidence and Assessment
5. Mastery Result

This approach preserves specialized engine independence while providing a consistent way for all engines to communicate with the platform.

**The objective is not to build the most complicated architecture. It is to build the simplest architecture that supports MÄTARA's educational goals and can grow without losing its structure.**

# ADR-0001: Adopt Rust as the Primary Programming Language

## Status

Accepted

## Context

MÄTARA requires a reliable, secure, performant, and maintainable
software foundation capable of supporting independent modules
and specialized educational engines.

## Decision

Rust is adopted as the primary programming language.

The project uses a Cargo workspace to organize applications
and independently maintainable components.

## Rationale

- Memory safety.
- Strong compile-time guarantees.
- High performance.
- Explicit error handling.
- Reliable concurrency.
- Strong tooling and dependency management.

## Consequences

All foundational components will use Rust.

External services and integrations may be connected through
well-defined interfaces when required.

## Scope

This decision establishes the primary implementation language.
It does not require every external system or service to be
implemented in Rust.

# ADR 0001 — Rust harness in a single monorepo

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

HospitalOS needs a runtime that runs unattended inside hospital infrastructure, executes actions against clinical systems and must be auditable. Early on, components change together often.

## Decision

1. Write the harness (agent loop, tool execution, limits, audit) in **Rust**.
2. Keep everything in **one Cargo workspace** (`hospitalos`) until a component becomes independently useful. Only then split it out (for example `hospitalos-abdm`, `hospitalos-his-connectors`).
3. Python stays for experiments and evaluation, not for the production runtime.

## Consequences

**Positive**
- Strong typing and exhaustive `match` make illegal agent states hard to represent.
- One binary that is easy to deploy on-premises with predictable memory use.
- One PR can change the harness and its callers together.

**Negative**
- Slower iteration than Python, and a smaller LLM-library ecosystem.
- I am learning Rust at the same time, so early code will be refactored.

## Alternatives considered

- **Python (LangGraph or similar):** fastest to prototype, but it hides the harness, and learning to build the harness is the point.
- **Multi-repo from day one:** too much coordination overhead before boundaries are known.

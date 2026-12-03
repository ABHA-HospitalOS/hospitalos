# HospitalOS architecture — v0 (Day 01)

## Core principle

**The model proposes; the harness disposes.** An LLM never touches a hospital system directly. It returns a proposed action, and deterministic Rust code decides whether to run it, runs it, checks the result and records it.

## Components

| Component | Responsibility | Status |
|---|---|---|
| Harness | Agent loop, tool dispatch, step limits, error handling | Day 01 skeleton |
| Model provider | One trait over hosted APIs, local models and test mocks | Trait defined |
| Tool registry | Typed, named capabilities the model may request | Basic map; typed schemas Day 04 |
| API | HTTP entry point for staff-facing clients | Day 02: Axum, `GET /health` (ADR 0002) |
| Skills | Domain operations (patient lookup, scheduling, …) | Day 06 |
| HIS connectors | Adapters to existing hospital software | Week 4 |
| ABDM / FHIR | National health-ID and record interoperability | Separate track |
| Audit trace | Full history of every run, for review and evaluation | `RunOutcome.history` |

## Safety boundaries (non-negotiable)

1. Unknown tools are rejected, never guessed.
2. Every run has a step limit.
3. Write operations will require an explicit authorisation layer before they exist.
4. After a write, the outcome is verified by reading it back from the source system.
5. No real patient data in the repository or in tests.

## Open questions

- Sync vs async loop: Day 01 is synchronous for clarity; it moves to Tokio when the API lands.
- Tool input format: plain strings today; JSON-schema-typed inputs on Day 03–04.

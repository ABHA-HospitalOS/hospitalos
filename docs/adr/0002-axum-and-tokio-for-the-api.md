# ADR 0002 — Axum on Tokio for the HTTP API

- **Status:** Accepted
- **Date:** 2026-12-04

## Context

HospitalOS needs an HTTP API for staff-facing clients and for health checks. Agent runs will call slow external services (LLM APIs, the HIS), so the server must handle many waiting requests without one thread per request.

## Decision

Use **Axum** as the web framework, running on the **Tokio** async runtime. Responses are serialised with **Serde**.

## Consequences

**Positive**
- Async I/O: thousands of in-flight LLM or HIS calls can wait without blocking threads.
- Axum is maintained by the Tokio team, so the harness can move to Tokio as well and share one runtime.
- The router is a plain value (`app()`), so tests call it in-process with no open port.

**Negative**
- Async Rust adds concepts (futures, `.await`, `Send` bounds) on top of ownership while I'm still learning.
- More dependencies to audit for a hospital deployment.

## Alternatives considered

- **Actix Web:** mature and fast, but its own actor model is a second thing to learn.
- **std-only HTTP server:** good for learning, wrong for production (no TLS, timeouts or routing).

## Follow-up

The harness from Day 01 is synchronous. It moves to async when the API first calls it (planned Day 08).

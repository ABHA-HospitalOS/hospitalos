# HospitalOS

An open-source, self-hosted multi-agent platform for hospital operations and interoperability.

> **Status: Day 01 — early prototype.** Nothing here is ready for clinical use. All data in this repository is synthetic.

## What it aims to do

- Coordinate specialised AI agents that automate repetitive hospital workflows
- Integrate with existing HIS software through typed connectors, instead of replacing it
- Provide ABDM / ABHA / FHIR interoperability
- Execute only **authorised** operations, and verify the real outcome in the HIS
- Run entirely inside the hospital's own infrastructure

## Architecture (planned)

```
            ┌──────────────────────────────────────────┐
 Staff ───▶ │  API (Axum)                              │
            └──────────────┬───────────────────────────┘
                           ▼
            ┌──────────────────────────────────────────┐
            │  Harness (Rust)                          │
            │  agent loop · tool registry · limits ·   │
            │  authorisation · audit trace             │
            └───┬──────────────┬───────────────┬───────┘
                ▼              ▼               ▼
         Model providers   Skills/tools    Memory / RAG
         (hosted, local)       │
                   ┌───────────┴────────────┐
                   ▼                        ▼
            HIS connectors           ABDM / FHIR
```

See [`docs/architecture.md`](docs/architecture.md) and the decision records in [`docs/adr/`](docs/adr/).

## Repository layout

| Path | Purpose |
|---|---|
| `crates/hospitalos-harness` | Core contracts: `ModelProvider`, `Tool`, `Agent` loop |
| `crates/hospitalos-api` | HTTP API (Axum); `GET /health` |
| `docs/` | Architecture notes and ADRs |

## Build and test

```bash
cargo test --workspace
```

## Run the API

```bash
cargo run -p hospitalos-api          # listens on 127.0.0.1:8080
curl http://127.0.0.1:8080/health    # {"status":"ok","service":"hospitalos-api","version":"0.0.1"}
```

Set `HOSPITALOS_PORT` to use a different port.

## Roadmap

| Week | Focus |
|---|---|
| 1 | Harness core, API, model provider abstraction, tool registry, first patient-lookup agent (synthetic data) |
| 2 | Multi-agent orchestration |
| 3 | Memory, RAG, evaluation, observability |
| 4 | Security, HIS connector SDK, deployment prototype |

## Data policy

This repository must never contain real patient data, credentials or hospital-specific configuration. See `.gitignore`.

## License

Apache-2.0

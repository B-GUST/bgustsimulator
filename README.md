# `bgustsimulator`

[![Crates.io](https://img.shields.io/crates/v/bgustsimulator.svg)](https://crates.io/crates/bgustsimulator) [![Docs.rs](https://docs.rs/bgustsimulator/badge.svg)](https://docs.rs/bgustsimulator) [![License](https://img.shields.io/badge/license-AGPL--3.0%20%7C%20Commercial-orange.svg)](./LICENSE) [![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org) [![GitHub](https://img.shields.io/badge/github-B--GUST%2Fbgustsimulator-181717.svg)](https://github.com/B-GUST/bgustsimulator) [![Docs](https://img.shields.io/badge/docs-mdBook-blue.svg)](https://bgustops.com/docs)

**Monte Carlo Simulation & Token-Cost Risk Evaluation Microservice built in Rust (`Axum`).**

---

## Features

- **Monte Carlo Cost & Throughput Modeling** — Simulates token budgets, latency distributions, and batch success probabilities before committing GPU/API spend.
- **Pipeline Risk Scoring** — Quantifies P50/P95/P99 cost variance and failure risk for large-scale document processing and multi-agent swarms.
- **OpenAPI-First Microservice** — Typed JSON endpoints documented with `utoipa-swagger-ui` and secured via `bgust-common`.

## Installation & Quickstart

```bash
cargo install bgustsimulator
bgustsimulator
```

## Configuration (Environment Variables)

| Variable | Default | Description |
|---|---|---|
| `JWT_SECRET` | — | JWT signing secret for API authentication |
| `SURREALDB_ENDPOINT` | `127.0.0.1:8000` | SurrealDB connection endpoint |
| `SURREALDB_NS` / `SURREALDB_DB` | `bgust` / `simulator` | Namespace and database |
| `REDPANDA_ENDPOINT` | `localhost:9094` | Kafka/Redpanda event broker endpoint |
| `ALLOWED_ORIGINS` | `http://localhost:3000` | Allowed CORS origins |
| `RUST_LOG` | `info,bgustsimulator=debug` | Structured log filter |

## Attributions & Credits

- [`axum`](https://github.com/tokio-rs/axum), [`rand`](https://github.com/rust-random/rand), [`tokio`](https://github.com/tokio-rs/tokio), [`utoipa`](https://github.com/juhaku/utoipa), [`bgust-common`](https://github.com/B-GUST/bgust-common) (MIT / Apache-2.0)

---

## Contributing

Contributions from the open-source community are warmly welcome!

1. Fork this repository and create a branch (`git checkout -b feat/your-improvement`).
2. Run formatting, linting, and tests before opening a PR:
   ```bash
   cargo fmt --check
   CARGO_BUILD_JOBS=2 cargo clippy -j 2 --all-targets
   CARGO_BUILD_JOBS=2 cargo test -j 2
   ```
3. Follow the guidelines in [`CONTRIBUTING.md`](./CONTRIBUTING.md) and never commit `.env` files, credentials, or binary model weights.
4. Open a Pull Request describing **why** the change matters, **what** changed, and **how** it was tested.

---

## License

Dual-licensed under **AGPL-3.0-only** ([`LICENSE`](./LICENSE)) and the optional **B-GUST Commercial License** ([`COMMERCIAL_LICENSE.md`](./COMMERCIAL_LICENSE.md)).

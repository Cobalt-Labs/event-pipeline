# Analytics Pipeline

A lightweight, self-hosted analytics pipeline written in Rust.

> **Status:** Early prototype / rough pipeline structure. Currently uses Rust's standard library only to establish the core ingest → transform → aggregate → sink flow before adding HTTP ingestion, persistent storage, and async batching.

## Architecture (Rough Draft)

```text
Raw Events ──▶ Ingest ──▶ Validate & Normalize ──▶ Aggregate ──▶ Sink (Report)
```

1. **Ingest** (`src/pipeline.rs`): Accepts raw event records (currently in-memory / line-delimited records).
2. **Transform** (`src/pipeline.rs`): Validates required fields, drops malformed/empty records, and normalizes paths and event names.
3. **Aggregate** (`src/pipeline.rs`): Computes summary metrics (total valid events, dropped events, unique sessions, counts by event kind, and top paths).
4. **Sink** (`src/pipeline.rs`): Formats and outputs the aggregated analytics report.

## Getting Started

```bash
# Run the sample pipeline demo
cargo run

# Run unit tests
cargo test
```

## Planned Next Steps

- [ ] HTTP ingestion endpoint (e.g., `axum`) for collecting live client events
- [ ] Structured JSON serialization (`serde` / `serde_json`)
- [ ] Buffered / windowed batching and background flush worker
- [ ] Persistent storage sink (SQLite / DuckDB / Parquet)
- [ ] Query API & lightweight dashboard

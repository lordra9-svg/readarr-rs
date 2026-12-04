# readarr-rs

A book automation server written in Rust, inspired by Readarr. The project is
MIT licensed and intentionally starts with a small, testable core: authors,
books, editions, a SQLite database, and a versioned HTTP API.

Metadata is **not implemented yet**. The API exposes a metadata status endpoint
and a search endpoint that returns `501 Not Implemented` until a provider is
wired in.

## Status

Implemented:

- Axum HTTP server with tracing and permissive CORS
- SQLite storage with migrations
- Author CRUD
- Book CRUD
- Edition creation/listing per book
- System status and health endpoints
- Empty queue endpoints
- Metadata provider trait with an unconfigured stub
- Integration tests covering the API

Planned:

- Metadata providers (rreading-glasses / Goodreads / Hardcover)
- Indexers and download clients
- Import pipeline and file organization
- Quality and metadata profiles
- Scheduler and task queue
- Readarr-compatible API surface

## Run

```bash
cargo run
```

Defaults:

- Listen: `0.0.0.0:8787`
- Database: `sqlite://data/readarr-rs.db?mode=rwc`

Environment:

| Variable | Default |
|---|---|
| `READARR_RS_HOST` | `0.0.0.0` |
| `READARR_RS_PORT` | `8787` |
| `READARR_RS_DATABASE_URL` | `sqlite://data/readarr-rs.db?mode=rwc` |

## API

```text
GET    /health
GET    /api/v1/system/status
GET    /api/v1/system/health

GET    /api/v1/author
POST   /api/v1/author
GET    /api/v1/author/{id}
PUT    /api/v1/author/{id}
DELETE /api/v1/author/{id}

GET    /api/v1/book
GET    /api/v1/book?authorId={id}
POST   /api/v1/book
GET    /api/v1/book/{id}
DELETE /api/v1/book/{id}
GET    /api/v1/book/{id}/edition
POST   /api/v1/book/{id}/edition

GET    /api/v1/metadata/status
GET    /api/v1/metadata/search?q=...

GET    /api/v1/queue
```

Example:

```bash
curl -X POST http://localhost:8787/api/v1/author \
  -H 'content-type: application/json' \
  -d '{"name":"Frank Herbert"}'
```

## Static musl build

```bash
rustup target add x86_64-unknown-linux-musl
MUSL_CC=/path/to/x86_64-linux-musl-gcc ./scripts/build-musl.sh
```

The result is a static-pie binary at
`target/x86_64-unknown-linux-musl/release/readarr-rs`. On distributions with
`musl-tools`, use `MUSL_CC=musl-gcc`.

## Test

```bash
cargo test
```

## Layout

```text
src/
  api/          HTTP handlers and routing
  config.rs     environment configuration
  db.rs         SQLite pool and migrations
  error.rs      API error mapping
  metadata/     provider trait and unconfigured stub
  models.rs     database models and request/response types
migrations/     SQLite schema
tests/          HTTP integration tests
```

## License

MIT. See [LICENSE](LICENSE).

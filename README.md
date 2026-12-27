# readarr-rs

A book automation server written in Rust, inspired by Readarr. The project is
MIT licensed and intentionally starts with a small, testable core: authors,
books, editions, a SQLite database, and a versioned HTTP API.

Metadata uses **OpenLibrary** by default: keyless, free, and throttled to a
polite request rate. The provider supports search plus author and work lookups.
Set `READARR_RS_METADATA_PROVIDER=none` to run without metadata.

All `/api/v1` routes except `auth/status`, `auth/setup`, `auth/login` and
`auth/logout` require authentication: either a session cookie from
`POST /api/v1/auth/login` or an `X-Api-Key` header. On a fresh database, call
`POST /api/v1/auth/setup` once to create the first user. The API key is
generated on first use and logged.

## Status

Implemented:

- Axum HTTP server with tracing and authentication middleware
- SQLite storage with migrations
- Author CRUD
- Book CRUD
- Edition creation/listing per book
- Indexer provider API for Newznab/Torznab indexers with secret field masking
  (secret-like names, including `_`/`-` variants, with any non-empty value)
- System status and health endpoints
- Empty queue endpoints
- OpenLibrary metadata provider (search, authors, works) with an unconfigured fallback
- Naming helpers: escaped braces, case-insensitive tokens, series-position padding, series-suffix cleanup, apostrophe-stripped search fallback, 255-byte truncation
- Media extension classification, including `.mka` and `.opus`
- URL path resolution with dot segments, Unicode-normalized path comparison and absolute library path validation
- Session-cookie and API-key authentication with first-run setup
- Integration tests covering the API

Planned:

- Additional metadata providers (Hardcover / rreading-glasses)
- Download clients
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
| `READARR_RS_METADATA_PROVIDER` | `openlibrary` (`none` disables metadata) |
| `READARR_RS_OPENLIBRARY_URL` | `https://openlibrary.org` |
| `READARR_RS_API_KEY` | generated on first use and stored in the database |
| `READARR_RS_SECURE_COOKIES` | `false` (set `true` behind HTTPS) |

## API

```text
GET    /health

POST   /api/v1/auth/setup
POST   /api/v1/auth/login
POST   /api/v1/auth/logout
GET    /api/v1/auth/status
GET    /api/v1/auth/me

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

GET    /api/v1/indexer
POST   /api/v1/indexer
GET    /api/v1/indexer/{id}
PUT    /api/v1/indexer/{id}
DELETE /api/v1/indexer/{id}
GET    /api/v1/indexer/schema
POST   /api/v1/indexer/test

GET    /api/v1/queue
```

Example:

```bash
curl -X POST http://localhost:8787/api/v1/auth/setup \
  -H 'content-type: application/json' \
  -d '{"username":"admin","password":"a-long-password"}'

curl -X POST http://localhost:8787/api/v1/author \
  -H 'content-type: application/json' \
  -H 'x-api-key: <key>' \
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

## Architecture

```text
HTTP (Axum)  ->  services  ->  repository traits  ->  SQLite implementation
```

- **API** handlers only translate HTTP to service calls and DTOs. They contain no SQL.
- **Services** hold domain rules: validation, sort names, ID generation, timestamps, cross-entity checks.
- **Repositories** are traits. `repositories/sqlite` is one implementation; a Postgres or in-memory implementation only needs new repository types and a new bootstrap function.
- **AppState** holds service objects, not a database pool.
- `bootstrap::sqlite_state` is the composition root that wires SQLite repositories into services.

## Layout

```text
src/
  api/             HTTP handlers, routing and request DTOs
  bootstrap.rs     composition root (SQLite state)
  config.rs        environment configuration
  db.rs            SQLite pool and migrations
  error.rs         API error mapping
  metadata/        provider trait and unconfigured stub
  models.rs        domain/output models
  repositories/    repository traits + SQLite implementation
  services/        domain services (no HTTP, no SQL)
  state.rs         AppState built from services
migrations/        SQLite schema
tests/             HTTP integration tests
```

## License

MIT. See [LICENSE](LICENSE).

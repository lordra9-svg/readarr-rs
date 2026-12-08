# Security and performance check — 2026-12-07

Scope: `lordra9-svg/readarr-rs` (`main` @ `93ba495`).

## Security

| Check | Result |
|---|---|
| `cargo audit` | **0 vulnerabilities, 0 warnings** after upgrading `serde_json` 1.0.154 → 1.0.157 |
| Fixed advisories | RUSTSEC-2026-0649, RUSTSEC-2026-0650 |
| `cargo deny` | advisories, licenses and sources pass with `deny.toml` |
| Gitleaks working tree | 0 |
| Gitleaks full history | 0 (11 commits) |
| GitHub Actions | checkout pinned; cache now pinned to a commit SHA |
| SQL | all queries use bound parameters |
| OpenLibrary query input | URL-encoded through `reqwest::Url` |

Residual risk: the HTTP API has **no authentication**, `CorsLayer::permissive()` allows any origin, and the default bind is `0.0.0.0:8787`. This is acceptable only on a trusted network or behind a reverse proxy with authentication.

## Performance

Environment: release build, SQLite on tmpfs, 100 authors seeded.

| Measurement | Result |
|---|---|
| Startup to `/health` | 19 ms |
| RSS after startup | ~9.4 MB |
| RSS after 100 authors | ~13.9 MB |
| Seed 100 authors | 78 ms (~0.78 ms each) |
| `/health` p50 / p95 | 0.27 / 0.72 ms |
| `/api/v1/author` p50 / p95 | 0.62 / 0.88 ms |
| Load: 500 requests, concurrency 20 | 2,778 req/s, p50 6.94 ms, p95 8.80 ms, p99 9.79 ms, all 200 |
| Release build | 8.77 s (dependencies prebuilt) |

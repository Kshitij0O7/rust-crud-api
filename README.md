## Rust CRUD API

A minimal HTTP CRUD service in Rust backed by PostgreSQL, containerized with Docker Compose.

- **Tech**: Rust (edition 2024), `postgres` crate, PostgreSQL 12, Docker/Compose
- **Port**: 8080
- **Routes**:
  - `POST /users` — create
  - `GET /users` — list
  - `GET /users/{id}` — get by id
  - `PUT /users/{id}` — update
  - `DELETE /users/{id}` — delete

### Prerequisites
- Docker and Docker Compose
- Optional (local run without Docker): Rust toolchain and a running PostgreSQL instance

### Quick start (Docker Compose)
```bash
cd /Users/kshitij/rust-projects/rust-crud-api
# Clean up any existing stack
docker compose down

# Build images (passes DATABASE_URL at build time for the Rust binary)
docker compose build --no-cache

# Start services
docker compose up -d

# Check app logs
docker compose logs rustapp | tail -n 200
```

The API should now be available at `http://localhost:8080`.

### Configuration
This project embeds the database URL at compile time using `env!("DATABASE_URL")`. The Compose file passes it as a build-arg:

```yaml
build:
  context: .
  dockerfile: Dockerfile
  args:
    DATABASE_URL: postgres://postgres:postgres@db:5432/postgres
```

If you need to change credentials/host, update the `DATABASE_URL` under `docker-compose.yml -> services.rustapp.build.args` and rebuild the image.

### API usage (cURL examples)
- **Create a user**:
```bash
curl -v -X POST http://localhost:8080/users \
  -H "Content-Type: application/json" \
  -d '{"name":"Alice","email":"alice@example.com"}'
```

- **List users**:
```bash
curl -v http://localhost:8080/users
```

- **Get user by id**:
```bash
curl -v http://localhost:8080/users/1
```

- **Update user**:
```bash
curl -v -X PUT http://localhost:8080/users/1 \
  -H "Content-Type: application/json" \
  -d '{"name":"Alice Updated","email":"alice+u@example.com"}'
```

- **Delete user**:
```bash
curl -v -X DELETE http://localhost:8080/users/1
```

### Database inspection
```bash
# List services
docker compose ps

# Connect to the DB container and inspect data
docker exec -it db psql -U postgres -d postgres -c "SELECT * FROM users;"
```

### Local development without Docker (optional)
Ensure PostgreSQL is running and reachable, then build/run with the database URL set at compile time:
```bash
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres
cargo run
```

Note: changing `DATABASE_URL` requires a rebuild because it is compiled into the binary.

### Troubleshooting
- **Edition error during Docker build (Cargo too old for 2024)**:
  - Update builder image in `Dockerfile` to a recent tag, e.g. `FROM rust:1.80-bookworm AS builder`.
  - Alternatively, set `edition = "2021"` in `Cargo.toml` (not recommended if you want 2024).

- **GLIBC mismatch at runtime**:
  - Ensure the runtime base image aligns with the builder (e.g., `debian:bookworm-slim`). This repo already uses bookworm for runtime.

- **API returns HTTP 500**:
  - Check app logs: `docker compose logs rustapp | tail -n 200`.
  - Verify DB is reachable from app container. From `rustapp`, try: `psql postgres://postgres:postgres@db:5432/postgres` (install `psql` temporarily if needed).

### Project layout
- `src/main.rs` — minimal HTTP server and handlers
- `Dockerfile` — multi-stage build; embeds `DATABASE_URL` at compile time
- `docker-compose.yml` — app + PostgreSQL
- `Cargo.toml` — dependencies and Rust edition

### Post Man Results:

![img](./image.png)

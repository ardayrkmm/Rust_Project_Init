# Template: rest-api

## Tujuan

Template `rest-api` menghasilkan REST API server menggunakan Axum framework.

## Cocok untuk

- REST API backends
- Microservices
- HTTP APIs
- Web services

## Tidak cocok untuk

- Frontend applications
- CLI tools
- Pure libraries
- WebSocket-only services

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    └── main.rs
```

## Dependencies

- **axum 0.7** - Web framework
- **tokio 1** - Async runtime
- **serde 1.0** - Serialization
- **serde_json 1.0** - JSON support
- **tower 0.4** - Middleware
- **tower-http 0.5** - HTTP middleware
- **tracing 0.1** - Logging
- **tracing-subscriber 0.3** - Log formatting

## Features

- Health check endpoint (`GET /health`)
- Example CRUD endpoint (`POST /items`)
- Request/response JSON serialization
- Logging dengan tracing
- Error handling
- State management

## Cara menggunakan

```bash
rust-project-init generate --name my_api --template rest-api
cd my_api
cargo run
# Server starts on http://127.0.0.1:3000

# In another terminal:
curl http://localhost:3000/health
curl -X POST http://localhost:3000/items \
  -H "Content-Type: application/json" \
  -d '{"name": "test"}'
```

## Validasi

Generated project harus:
- Lolos `cargo check`
- Lolos `cargo test`
- Server bisa dijalankan
- Endpoints merespons dengan benar
- JSON serialization works

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/health` | Health check |
| POST | `/items` | Create item |

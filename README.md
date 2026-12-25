# ShipKit

A reusable, production-oriented **Rust / Axum** backend foundation designed to accelerate new API projects with consistent infrastructure instead of rebuilding boilerplate from scratch.

## Features

- **Auth & Authorization:** JWT-based auth utilities and route protection middleware
- **Database Layer:** PostgreSQL pooling with `SQLx` and versioned SQL migrations
- **Error Handling & Responses:** Standardized API response envelopes and centralized error mapping
- **Middleware & Observability:** Request logging, CORS configuration, and health checks
- **Core Modules:** Config loading, validation, storage, email, and shared services

## Tech Stack

- **Backend:** Rust, Axum, Tokio, Serde
- **Database:** PostgreSQL, SQLx
- **Deployment:** Docker, Nginx (reverse proxy template)

## Project Structure

```text
shipkit/
├── src/
│   ├── auth/
│   ├── config/
│   ├── database/
│   ├── errors/
│   ├── handlers/
│   ├── middleware/
│   ├── models/
│   ├── services/
│   ├── storage/
│   ├── utils/
│   └── main.rs
├── migrations/
├── .env.example
├── Cargo.toml
├── Cargo.lock
└── README.md

# new-axum-project

A reusable Rust backend foundation built with **Axum**.

This project is designed to provide the common backend infrastructure needed across different applications, allowing new projects to start from an established foundation instead of rebuilding the same functionality from scratch.

## Purpose

`new-axum-project` contains reusable backend components such as:

* Models
* Error handling
* Authentication and authorization
* Middleware
* Database utilities
* Services
* API responses
* Validation
* Configuration
* Logging
* Storage
* Email
* Common utilities

The project is intended to serve as a starting point for future Rust/Axum applications.

## Tech Stack

* Rust
* Axum
* Tokio
* SQLx
* PostgreSQL
* Serde
* Docker

## Project Structure

```text
new-axum-project/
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
│
├── migrations/
├── Cargo.toml
├── Cargo.lock
├── .env
└── README.md
```

## Getting Started

Install the dependencies and build the project:

```bash
cargo build
```

Run the application:

```bash
cargo run
```

Check the project:

```bash
cargo check
```

Run tests:

```bash
cargo test
```

## Environment Variables

Create a `.env` file containing the required configuration.

Example:

```env
DATABASE_URL=postgres://user:password@localhost/database
JWT_SECRET=your-secret
```

Do not commit `.env` or other secrets to Git.

## Philosophy

The goal of this project is simple:

> **Build common backend functionality once and reuse it across projects.**

Individual applications can build their own business logic on top of this foundation while keeping common backend functionality consistent.

## Status

This project is continuously evolving as new reusable backend components are developed.

## License

Private project.

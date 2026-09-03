# Understanding `tracing` and `tracing_subscriber` in Rust

> A beginner-to-advanced guide for learning Rust's tracing ecosystem. This document is intended to be kept as a reference while building applications with Axum, Tokio, or other async Rust frameworks.

---

# Table of Contents

1. Introduction
2. Why Not `println!`?
3. What is `tracing`?
4. What is `tracing_subscriber`?
5. Installing
6. Your First Log
7. Log Levels
8. Structured Logging
9. Events vs Spans
10. Entering Spans Manually
11. The `#[instrument]` Macro
12. The Subscriber Registry
13. Layers
14. Filtering Logs
15. Environment Variables (`RUST_LOG`)
16. JSON Logging
17. Multiple Layers
18. Logging in Axum
19. Production Setup
20. Best Practices
21. Mental Models
22. Cheat Sheet

---

# 1. Introduction

When you're first learning Rust, logging usually begins with:

```rust
println!("Hello");
```

That's fine for tiny applications.

But imagine you're building:

- A REST API
- A WebSocket server
- A CAD application
- A game server
- A microservice

Suddenly you have:

- thousands of requests
- many users
- multiple threads
- asynchronous tasks

You need more than `println!`.

This is where **tracing** comes in.

---

# 2. Why Not `println!`?

Suppose your server prints:

```
User logged in
Database connected
Upload complete
Error
User logged in
```

Questions:

- Which user?
- Which request?
- What time?
- Which endpoint?
- What caused the error?

There is almost no useful context.

---

# 3. What is `tracing`?

Think of **tracing** as a reporter.

It reports what your application is doing.

Example:

```rust
use tracing::info;

info!("Application started");
```

Notice something interesting.

Nothing appears.

Why?

Because `tracing` **does not print anything**.

It only creates events.

Something else must receive those events.

---

# 4. What is `tracing_subscriber`?

`tracing_subscriber` is the component that listens to events.

Think of this:

```
Application

     │

     ▼

  tracing

     │

     ▼

Subscriber

     │

     ▼

Console
```

Without a subscriber:

```
Application

↓

Nobody listening
```

Nothing gets printed.

---

# 5. Installing

Cargo.toml

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

---

# 6. Your First Log

```rust
use tracing::info;

fn main() {
    tracing_subscriber::fmt::init();

    info!("Server started");
}
```

Output:

```
2026-07-06T12:30:00Z INFO Server started
```

---

# 7. Log Levels

Rust provides several logging levels.

```rust
use tracing::{
    trace,
    debug,
    info,
    warn,
    error,
};

trace!("Very detailed");

debug!("Useful for developers");

info!("Application started");

warn!("Disk almost full");

error!("Database connection failed");
```

Think of them as:

```
TRACE
↓

DEBUG
↓

INFO
↓

WARN
↓

ERROR
```

## TRACE

Everything.

Very noisy.

Useful when debugging.

---

## DEBUG

Information useful to developers.

---

## INFO

Normal application events.

Examples:

- User logged in
- File uploaded
- Server started

---

## WARN

Something unexpected happened.

But the application can continue.

---

## ERROR

Something failed.

---

# 8. Structured Logging

Instead of:

```rust
info!("User uploaded file");
```

Write:

```rust
info!(
    user_id = 42,
    filename = "gear.step",
    "Upload complete"
);
```

Output:

```
INFO Upload complete

user_id=42

filename=gear.step
```

Machines can search these fields.

This is called **structured logging**.

---

# 9. Events vs Spans

This is the most important concept.

## Events

An event is something that happened.

```
User logged in
```

A single moment.

---

## Spans

A span represents work happening over time.

Example:

```
Upload starts

↓

Read file

↓

Convert STEP

↓

Save database

↓

Upload ends
```

Everything belongs to one span.

---

# 10. Entering Spans Manually

```rust
use tracing::{info, info_span};

fn main() {
    tracing_subscriber::fmt::init();

    let span = info_span!("upload");

    let _guard = span.enter();

    info!("Reading file");

    info!("Saving");
}
```

Output:

```
upload

    Reading file

    Saving
```

Everything is grouped together.

---

# 11. The `#[instrument]` Macro

Instead of manually creating spans:

```rust
fn upload(id: u32) {

}
```

Simply write:

```rust
use tracing::instrument;

#[instrument]
fn upload(id: u32) {

}
```

The subscriber automatically records:

- entering the function
- leaving the function
- arguments

This becomes extremely useful for APIs.

---

# 12. The Subscriber Registry

The registry is the root subscriber.

Think of it like a container.

```
Registry

├── Formatter

├── Filter

├── JSON

├── Metrics

└── OpenTelemetry
```

Create one:

```rust
tracing_subscriber::registry();
```

Initially it's empty.

---

# 13. Layers

Every `.with(...)` adds another capability.

```rust
use tracing_subscriber::{
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

tracing_subscriber::registry()
    .with(
        tracing_subscriber::fmt::layer()
    )
    .init();
```

Visual representation:

```
Registry

│

├── Console Layer

├── JSON Layer

├── Metrics Layer

└── OpenTelemetry Layer
```

---

# 14. Filtering Logs

Suppose your application produces:

```
TRACE

DEBUG

INFO

WARN

ERROR
```

Maybe you only want warnings.

```rust
use tracing_subscriber::EnvFilter;

tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::new("warn")
    )
    .init();
```

Output:

```
WARN

ERROR
```

Everything else is ignored.

---

# 15. Environment Variables (`RUST_LOG`)

Instead of changing code:

```rust
EnvFilter::new("info")
```

Use:

```bash
RUST_LOG=trace cargo run
```

or

```bash
RUST_LOG=debug cargo run
```

Examples:

```
RUST_LOG=info
```

Shows:

```
INFO
WARN
ERROR
```

---

```
RUST_LOG=warn
```

Shows:

```
WARN
ERROR
```

---

```
RUST_LOG=trace
```

Shows everything.

---

# 16. JSON Logging

Humans like:

```
INFO Upload complete
```

Machines prefer:

```json
{
  "timestamp":"...",
  "level":"INFO",
  "user_id":42,
  "message":"Upload complete"
}
```

Enable JSON:

```rust
tracing_subscriber::fmt()
    .json()
    .init();
```

Useful with:

- Grafana
- Loki
- Datadog
- Elasticsearch

---

# 17. Multiple Layers

One event can go to many places.

```
Application

↓

Registry

↓

Console

↓

JSON

↓

Metrics

↓

Tracing Backend
```

One log statement:

```rust
info!("Hello");
```

Every layer receives it.

---

# 18. Logging in Axum

Typical request flow:

```
Request

↓

Authentication

↓

Database

↓

Business Logic

↓

Response
```

Instrument handlers:

```rust
use tracing::instrument;

#[instrument]
async fn upload_model() {
    // ...
}
```

Now every request automatically records:

- duration
- parameters
- nested spans
- errors

---

# 19. Production Setup

```rust
use tracing_subscriber::{
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
};

fn main() {
    tracing_subscriber::registry()
        .with(
            EnvFilter::from_default_env()
        )
        .with(
            tracing_subscriber::fmt::layer()
        )
        .init();
}
```

Later you can add:

```
Registry

├── EnvFilter

├── Console

├── JSON

├── OpenTelemetry

├── Metrics

└── Distributed Tracing
```

---

# 20. Best Practices

✅ Use `info!` for normal application activity.

✅ Use `debug!` for developer information.

✅ Use `warn!` for recoverable issues.

✅ Use `error!` for failures.

✅ Prefer structured fields.

Instead of:

```rust
info!("User {} uploaded {}", id, filename);
```

Write:

```rust
info!(
    user_id = id,
    filename = filename,
    "Upload complete"
);
```

Always instrument important functions.

```rust
#[instrument]
async fn create_project() {

}
```

---

# 21. Mental Models

## tracing

The reporter.

Creates events and spans.

---

## Subscriber

The listener.

Receives telemetry.

---

## Registry

The manager.

Holds all subscriber layers.

---

## Layer

A plugin.

Each one performs a different job.

Examples:

- Console output
- JSON output
- Metrics
- OpenTelemetry

---

## Event

A photograph.

One instant.

```
User logged in
```

---

## Span

A movie.

Represents work over time.

```
Request

↓

Authentication

↓

Database

↓

Response
```

---

# 22. Cheat Sheet

Initialize:

```rust
tracing_subscriber::fmt::init();
```

Information:

```rust
info!("Server started");
```

Debug:

```rust
debug!("Connected");
```

Warning:

```rust
warn!("Low disk");
```

Error:

```rust
error!("Database failed");
```

Structured logging:

```rust
info!(
    user_id = 42,
    filename = "part.step",
    "Upload complete"
);
```

Manual span:

```rust
let span = tracing::info_span!("upload");
let _guard = span.enter();
```

Instrument function:

```rust
#[instrument]
async fn upload() {

}
```

Filter logs:

```bash
RUST_LOG=debug cargo run
```

JSON logging:

```rust
tracing_subscriber::fmt()
    .json()
    .init();
```

---

# Final Summary

Remember these three ideas:

1. **`tracing` creates telemetry.** It emits events and spans but doesn't display them.
2. **`tracing_subscriber` consumes telemetry.** It formats, filters, and sends events to outputs such as the console, JSON, or observability platforms.
3. **The registry and layers make it extensible.** Start simple, then add filtering, JSON logging, metrics, or distributed tracing as your application grows.

If you understand:

- Events
- Spans
- Structured fields
- `#[instrument]`
- Registry
- Layers
- Filters

you have a solid foundation for production-grade logging and tracing in Rust.
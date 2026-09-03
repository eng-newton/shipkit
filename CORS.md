# Understanding CORS in Rust (Beginner → Advanced)

> A complete guide to understanding **Cross-Origin Resource Sharing (CORS)** in Rust, especially when building APIs with **Axum**. This guide explains what CORS is, why browsers enforce it, how to configure it, common mistakes, and production best practices.

---

# Table of Contents

1. What is CORS?
2. Why Does CORS Exist?
3. What is an Origin?
4. Same-Origin Policy
5. How CORS Works
6. Simple Requests
7. Preflight Requests
8. Request Flow
9. Installing CORS in Axum
10. Allowing Specific Origins
11. Allowing Multiple Origins
12. Allowing Any Origin
13. Allowing Methods
14. Allowing Headers
15. Allowing Credentials
16. Preflight Requests Explained
17. Common CORS Errors
18. Development vs Production
19. Security Best Practices
20. Complete Axum Example
21. Mental Models
22. Cheat Sheet

---

# 1. What is CORS?

CORS stands for:

**Cross-Origin Resource Sharing**

It is a browser security mechanism that controls whether a web page is allowed to communicate with another server.

Suppose:

```
Frontend

http://localhost:3000
```

tries to call

```
Backend

http://localhost:8080
```

The browser asks:

> "Is this allowed?"

If the backend says yes:

✅ Request succeeds.

If not:

❌ Browser blocks it.

---

# 2. Why Does CORS Exist?

Imagine visiting:

```
https://mybank.com
```

While logged in.

Now imagine opening another tab:

```
https://evil-site.com
```

Without CORS:

The evil website could secretly call:

```
https://mybank.com/api/transfer
```

using your login cookies.

That would be a disaster.

CORS prevents websites from making unauthorized cross-origin requests.

---

# 3. What is an Origin?

An origin consists of:

```
Protocol

+

Host

+

Port
```

Example:

```
https://example.com:443
```

Origin =

- Protocol → https
- Host → example.com
- Port → 443

---

Examples

```
http://localhost:3000
```

Different from

```
http://localhost:8080
```

because the port changed.

---

Different protocol:

```
http://example.com
```

vs

```
https://example.com
```

Different origin.

---

Different hostname:

```
api.example.com
```

vs

```
example.com
```

Different origin.

---

# 4. Same-Origin Policy

Browsers enforce something called the

**Same-Origin Policy**

This means:

```
Frontend

↓

Can freely access

↓

Same Origin
```

Example:

```
https://example.com

↓

https://example.com/api
```

Works.

---

Different origin:

```
https://example.com

↓

https://api.example.com
```

Blocked unless CORS allows it.

---

# 5. How CORS Works

Suppose your frontend makes this request.

```
GET /users
```

The browser automatically adds:

```
Origin: http://localhost:3000
```

Your backend responds:

```
Access-Control-Allow-Origin:
http://localhost:3000
```

Browser checks.

If they match:

✅ Allow response.

Otherwise:

❌ Block response.

---

# 6. Simple Requests

Some requests are considered simple.

Example:

```
GET

POST

HEAD
```

with standard headers.

These go directly to the server.

---

Example

```
Browser

↓

GET /users

↓

Server

↓

Response
```

Very straightforward.

---

# 7. Preflight Requests

Some requests are considered dangerous.

Examples:

- DELETE
- PUT
- PATCH
- Custom headers
- Authorization header

Before sending them, the browser asks permission.

It sends:

```
OPTIONS
```

This is called the

**Preflight Request**

---

# 8. Request Flow

Example:

```
Frontend

↓

OPTIONS /users

↓

Backend

↓

"Yes, DELETE is allowed."

↓

Browser

↓

DELETE /users

↓

Backend

↓

Success
```

No permission?

The DELETE request is never sent.

---

# 9. Installing CORS in Axum

Cargo.toml

```toml
tower-http = { version = "0.6", features = ["cors"] }
```

Import:

```rust
use tower_http::cors::CorsLayer;
```

---

# 10. Allowing Specific Origins

Example:

```rust
use axum::Router;
use tower_http::cors::CorsLayer;
use http::Method;

let app = Router::new()
    .layer(
        CorsLayer::new()
            .allow_origin(
                "http://localhost:3000"
                    .parse()
                    .unwrap()
            )
    );
```

Now only

```
http://localhost:3000
```

may access your API.

---

# 11. Allowing Multiple Origins

```rust
use tower_http::cors::CorsLayer;
use http::HeaderValue;

let cors = CorsLayer::new()
    .allow_origin([
        HeaderValue::from_static("http://localhost:3000"),
        HeaderValue::from_static("https://myapp.com"),
    ]);
```

Useful for:

- Local development
- Production frontend

---

# 12. Allowing Any Origin

```rust
use tower_http::cors::Any;

let cors = CorsLayer::new()
    .allow_origin(Any);
```

Equivalent to:

```
Access-Control-Allow-Origin: *
```

Good for:

- Public APIs

Bad for:

- Authenticated applications

---

# 13. Allowing Methods

Example:

```rust
use http::Method;

let cors = CorsLayer::new()
    .allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::DELETE,
    ]);
```

Now those HTTP methods are accepted.

---

# 14. Allowing Headers

Suppose the frontend sends:

```
Authorization
```

The backend must allow it.

```rust
use tower_http::cors::Any;

let cors = CorsLayer::new()
    .allow_headers(Any);
```

Or:

```rust
.allow_headers([
    http::header::AUTHORIZATION,
    http::header::CONTENT_TYPE,
]);
```

---

# 15. Allowing Credentials

If your frontend sends:

- Cookies
- Session IDs

Enable credentials.

```rust
let cors = CorsLayer::new()
    .allow_credentials(true);
```

Important:

You **cannot** use

```
allow_origin(Any)
```

together with

```
allow_credentials(true)
```

Browsers reject this combination because it would allow any website to send authenticated requests.

---

# 16. Preflight Requests Explained

Example:

```
fetch("/users", {
    method: "DELETE",
    headers: {
        Authorization: "Bearer ..."
    }
})
```

Browser first sends:

```
OPTIONS /users
```

Headers:

```
Origin

Access-Control-Request-Method

Access-Control-Request-Headers
```

Server replies:

```
Access-Control-Allow-Origin

Access-Control-Allow-Methods

Access-Control-Allow-Headers
```

If approved:

Browser sends the real request.

---

# 17. Common CORS Errors

## Error

```
No Access-Control-Allow-Origin header
```

Meaning:

Backend forgot to enable CORS.

---

## Error

```
Blocked by CORS policy
```

Meaning:

Browser rejected the response.

---

## Error

```
Preflight request failed
```

Meaning:

OPTIONS request failed.

Usually because:

- missing method
- missing header
- missing origin

---

# 18. Development vs Production

Development:

```
Frontend

http://localhost:3000

Backend

http://localhost:8080
```

Need CORS.

---

Production:

Sometimes:

```
https://myapp.com

↓

Reverse Proxy

↓

Backend
```

Same origin.

Often CORS isn't even needed.

---

# 19. Security Best Practices

✅ Allow only known origins.

Good:

```rust
.allow_origin(
    "https://myapp.com".parse().unwrap()
)
```

---

Avoid:

```rust
.allow_origin(Any)
```

for authenticated APIs.

---

Only allow methods you use.

Example:

```
GET

POST
```

instead of every method.

---

Only allow required headers.

---

Don't expose sensitive APIs publicly.

---

# 20. Complete Axum Example

```rust
use axum::Router;
use http::{
    Method,
    header,
};
use tower_http::cors::CorsLayer;

let cors = CorsLayer::new()
    .allow_origin(
        "http://localhost:3000"
            .parse()
            .unwrap()
    )
    .allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::DELETE,
    ])
    .allow_headers([
        header::CONTENT_TYPE,
        header::AUTHORIZATION,
    ])
    .allow_credentials(true);

let app = Router::new()
    .layer(cors);
```

This is a common setup for local development.

---

# 21. Mental Models

## Browser

The security guard.

It decides whether JavaScript can access another origin.

---

## Backend

The building manager.

It tells the browser:

"These websites are allowed."

---

## Origin

A complete address.

```
Protocol

+

Host

+

Port
```

---

## Preflight

A permission slip.

Before doing something potentially risky:

```
Browser

↓

"Can I?"

↓

Server

↓

"Yes."

↓

Real request
```

---

## CORS

Not authentication.

Not authorization.

It is simply:

> A browser security policy.

Your backend still needs proper authentication and authorization.

---

# 22. Cheat Sheet

Allow localhost:

```rust
.allow_origin(
    "http://localhost:3000"
        .parse()
        .unwrap()
)
```

Allow all origins:

```rust
.allow_origin(Any)
```

Allow methods:

```rust
.allow_methods([
    Method::GET,
    Method::POST,
])
```

Allow headers:

```rust
.allow_headers([
    header::AUTHORIZATION,
    header::CONTENT_TYPE,
])
```

Allow credentials:

```rust
.allow_credentials(true)
```

Enable CORS:

```rust
Router::new()
    .layer(cors)
```

---

# Final Summary

Remember these five ideas:

1. **An origin is defined by its protocol, host, and port.**
2. **Browsers enforce the Same-Origin Policy to protect users.**
3. **CORS is the mechanism a server uses to tell browsers which origins may access its resources.**
4. **Simple requests go directly to the server, while more complex requests often require a preflight (`OPTIONS`) request first.**
5. **Configure CORS as narrowly as possible in production—only allow the origins, methods, and headers your application actually needs.**

Once you understand **origins**, **same-origin policy**, **preflight requests**, **headers**, and **`CorsLayer`**, you'll be able to confidently configure CORS
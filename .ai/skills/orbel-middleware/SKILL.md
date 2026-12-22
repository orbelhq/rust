---
name: orbel-middleware
description: Add behaviour around the requests of an Orbel Rust API (CORS, rate limit, cache, a middleware of your own). Use when a browser app calls the API, when limiting clients, caching a result or writing a middleware.
---

# Middlewares

A middleware is a layer of [tower](https://docs.rs/tower).

| Scope | Where |
| --- | --- |
| Every route | `.layer(...)` on the `App`, in `src/routes/api.rs` |
| Some routes | `.layer(...)` on their `Router`, after them, in `src/<domain>/interface/routes.rs` |

- Rate limit: `Throttle::new(60, Duration::from_mins(1))` answers `429` with `Retry-After`; a stricter one for a sign-in:
  `Throttle::new(5, Duration::from_mins(1))`. Each process counts its own requests, unless `Throttle::shared` gives
  them a `RateCounter` of yours on a store that they share, such as Redis. Behind a load balancer,
  `TRUSTED_PROXIES=10.0.0.0/8` in `.env` counts each client by its address from `X-Forwarded-For`.
- Browsers of other origins: `orbel::cors([HeaderValue::from_static("https://app.example.com")])`, with
  `.allow_credentials(true)` when that site signs in with the cookie.

# Write one

It is an async function, in `src/middleware.rs` that `src/lib.rs` declares, given to `orbel::axum::middleware::from_fn`:

```rust
/// Refuses a request that does not name its client.
pub(crate) async fn require_client(request: Request, next: Next) -> Result<Response> {
    if request.headers().contains_key("x-client") {
        return Ok(next.run(request).await);
    }

    Err(Problem::new(StatusCode::FORBIDDEN, "Name your client in X-Client."))
}
```

`Request`, `Next` and `Response` come from `orbel::axum` (`extract`, `middleware`, `response`), the rest from `orbel`. A test
covers the refused and the accepted request, then `cargo xtask check`.

# Cache

`Cache::new(&config.cache_path)`, a field of `Context`, keeps values in files: `cache.remember("stats.total", lifetime, async || count().await)` gives
the value of the key, or that of the closure, then kept. `cargo run --bin orbel -- cache clear` empties it.

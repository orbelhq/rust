---
name: orbel-sessions
description: Sign clients in and protect routes in an Orbel Rust API (Bearer sessions, cookie and CSRF, rate limit). Use when adding a login, a logout or a private route.
---

# Sessions

The handlers of sign-in live in a domain, `src/auth/handlers.rs`, and check the credentials through its service. `Auth` is
the state of its routes: `accounts`, the service, and `sessions`, which is `app.sessions()`.

```rust
/// `POST /v1/sessions`: a session for the account of these credentials, `401` otherwise.
pub(crate) async fn sign_in(
    State(auth): State<Auth>,
    Json(params): Json<Credentials>,
) -> Result<Resource<SessionResponse>> {
    let account = auth.accounts.check(params).await?.ok_or_else(wrong_credentials)?;
    let signed_in = SignedIn { id: account.id, name: account.name };
    let session = auth.sessions.start(&account.id.to_string(), signed_in).await?;

    Ok(Resource(SessionResponse { token: session.token().to_owned() }))
}

/// `DELETE /v1/sessions`, on a route with `.require_session()`.
pub(crate) async fn sign_out(State(auth): State<Auth>, session: Session<SignedIn>) -> Result<NoContent> {
    auth.sessions.end(&session).await?;

    Ok(NoContent)
}
```

- Check the credentials against a stored hash, never a password in clear: the crate `argon2`, inside
  `tokio::task::spawn_blocking`, as it takes long on purpose.
- An unknown email and a wrong password take the same time and get the same answer, or anyone learns who has an account.
  Verify the password in both cases, against the hash of a random text, made once at start, when the email is unknown:

```rust
let account = self.table.select().filter("email", Some(params.email)).first().await?;
let hash = account.as_ref().map_or_else(|| self.unknown.clone(), |account| account.password_hash.clone());
let is_right = spawn_blocking(move || is_password(&hash, &params.password)).await.map_err(io::Error::from)?;

Ok(account.filter(|_| is_right))
```

- A `None` is a `401` of the handler, which says how to sign in:
  `Problem::new(StatusCode::UNAUTHORIZED, "The email or the password is wrong.").with_header(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))`.
- What a session holds, `SignedIn`, is a struct of its own that derives `Serialize` and `Deserialize`: an id and a name,
  never the account nor its hash.
- `.require_session()` after a route answers `401` without `Authorization: Bearer <token>`; its handler takes
  `session: Session<SignedIn>` and reads `session.values`, or `session.account()`, the name given to `start`.
- Tokens are opaque; only a hash of each is stored, in the cache, for `SESSION_LIFETIME` seconds. After a change of
  rights, `sessions.rotate(session).await?` gives a new token. Of the requests that rotate a token at once, one gets the
  new session and the others a `401`.
- `start` takes the name of the account, here its id. When a password changes or an account closes,
  `sessions.end_all(&id.to_string()).await?` ends its sessions on every device.
- The files of the cache serve one server. For several behind a load balancer, give the `App` a store that they share, in
  `src/bootstrap/app.rs`: `app.session_store(store)`, where `store` is `DatabaseSessions::new(app.storage())` for the database, whose documentation has the
  migration and the task that deletes the expired rows, or `tower-sessions-redis-store` for Redis.
- For a browser, `SESSION_COOKIE=true`: answer the header `Set-Cookie` of `sessions.cookie(&session)`, as
  `Ok(([(header::SET_COOKIE, cookie)], Resource(...)))`, and give `session.csrf_token()` in the body; the browser sends it
  in `X-CSRF-Token` on every `POST`, `PUT`, `PATCH` and `DELETE`. On sign-out, answer `sessions.expired_cookie()`.
- Rate limit of the sign-in, and browsers of other origins: skill `orbel-middleware`.

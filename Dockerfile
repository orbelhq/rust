# The API in a small image: docker compose up. Images pinned by digest: Dependabot moves
# that of the server, and the one of Rust has the version of rust-toolchain.toml, which a test compares.
FROM rust:1.97.0-slim-trixie@sha256:686a437ead83701e8f871e66e838c3ec55f46b5fc235b025756396ac823bdc51 AS build
WORKDIR /src
# The C compiler of the image builds SQLite, which the binary holds.
COPY . .
# The cache keeps the crates: a change of the code does not download them again.
RUN --mount=type=cache,target=/usr/local/cargo/registry cargo build --release --locked --bins

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
WORKDIR /app
COPY --from=build /src/target/release/app /app/api
COPY --from=build /src/target/release/orbel /app/orbel
COPY --chown=nonroot:nonroot storage /app/storage
# Listen on every interface of the container: the port is published on 127.0.0.1 of the host only.
ENV APP_ENV=production HOST=0.0.0.0 PORT=8000
EXPOSE 8000
ENTRYPOINT ["/app/api"]

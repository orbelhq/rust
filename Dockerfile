# The API in a small image: docker compose up. Images pinned by digest; Dependabot moves the pins forward.
FROM rust:1.100.0-slim-trixie@sha256:24516ae4487ab804e3db145c93f7240e58e225587ab9b7c62ea31a218727bf67 AS build
WORKDIR /src
# The C compiler of the image builds SQLite, which the binary holds.
COPY . .
RUN cargo build --release --locked --package app

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
WORKDIR /app
COPY --from=build /src/target/release/app /app/api
COPY --chown=nonroot:nonroot storage /app/storage
# Listen on every interface of the container: the port is published on 127.0.0.1 of the host only.
ENV APP_ENV=production HOST=0.0.0.0 PORT=8000
EXPOSE 8000
ENTRYPOINT ["/app/api"]

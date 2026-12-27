---
name: orbel-mcp
description: Use the MCP servers of an Orbel Rust API. Use when an agent needs the routes, the OpenAPI document or the checks, or when the API must be callable by AI agents.
---

# MCP

## While writing the project

`.mcp.json` starts `cargo run --quiet --bin orbel -- mcp`, a server on stdio with three tools that answer JSON:
`routes`, `openapi` and `check`. Prefer them to reading files: `routes` lists every route with its handler, its summary
and its input. The first two describe the code that was compiled when the server started: start it again after a change.

## In the API

Add the feature `mcp` to `orbel` in `Cargo.toml`.

`.mcp()` on a route makes it a tool of `POST /mcp` for AI agents: `get("/products", handlers::list).mcp()` gives the
tool `get_v1_products`, with the parameters of the path and the fields of its input as input schema. A call runs through
the middlewares of its route, its validation, its session and its handler, as an HTTP request. Expose only what an agent
should do.

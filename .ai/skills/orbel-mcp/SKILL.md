---
name: orbel-mcp
description: Use the MCP servers of an Orbel Rust API. Use when an agent needs the routes or the OpenAPI document, or when the API must be callable by AI agents.
---

# MCP

## While writing the project

`.mcp.json` starts `cargo run --quiet --bin orbel -- mcp`, a server on stdio with two tools that answer JSON: `routes` and
`openapi`. Prefer them to reading files: `routes` lists every route with its summary and whether it needs a session. They
describe the code that was compiled when the server started: start it again after a change.

The checks are not a tool: run `cargo xtask check`.

## In the API

`.mcp()` after a route makes it a tool of `POST /mcp` for AI agents: `.get("/products", interface::list).mcp()` gives the
tool `get_v1_products`, with the parameters of the path and the fields of its input as input schema. A call runs through
the same middlewares, validation, session and handler as an HTTP request. Expose only what an agent should do.

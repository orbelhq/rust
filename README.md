<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/orbelhq/rust/1.x/.github/art/orbel-logotype-reverse.svg">
    <img src="https://raw.githubusercontent.com/orbelhq/rust/1.x/.github/art/orbel-logotype.svg" alt="Orbel" width="260">
  </picture>
</p>

<p align="center"><strong>Production APIs, domain by domain.</strong></p>

## About Orbel

> [!IMPORTANT]
> Orbel 4 is in preparation: this branch holds no code yet. To start an API today, use
> [Orbel 1](https://github.com/orbelhq/rust/tree/1.x).

Orbel is an open source framework for JSON APIs that run in production. This repository will be the starting point of
your API in Rust: a small project that belongs to you, where you only write your business code. The technical part is
in the [core](https://github.com/orbelhq/rust-framework/tree/4.x), which you install and never edit. Orbel 4 is
designed so that:

- Each part of your business, such as orders or products, has its own folder.
- In that folder, a page lists the rules in plain language, and the code follows them.
- Every file has a fixed place, so you always know where to look.
- A new project starts without installing a database. You can move to MySQL or PostgreSQL later, with one setting.
- You only get the features you turn on.
- One command checks your project before you publish it.

## Learning Orbel

The documentation of Orbel 4 will come with its first release. Until then, the
[installation guide of Orbel 1](https://orbelhq.com/rust/1.x/installation) takes you to a first API.

## Building with AI Agents

The project will include instructions for AI agents. They read your rules, write the code, and run the same checks as
you.

## Contributing

Thank you for considering contributing to Orbel! The [contribution guide](CONTRIBUTING.md) explains how to help.

## Code of Conduct

To keep the Orbel community welcoming to all, please read and respect the
[Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/rust-framework/security/policy).

## License

Orbel is open source software licensed under the [MIT license](https://github.com/orbelhq/rust/blob/1.x/LICENSE).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/orbelhq/art/main/logo/orbel-logotype-reverse.svg">
    <img src="https://raw.githubusercontent.com/orbelhq/art/main/logo/orbel-logotype.svg" alt="Orbel" width="260">
  </picture>
</p>

<p align="center"><strong>You write the rules. Your API keeps them.</strong></p>

## About Orbel

> [!IMPORTANT]
> Orbel is under active development: some of what this page describes is not available yet.

Orbel is an open source framework for JSON APIs that run in production. This repository is the starting point of your
API in Rust: a small project that belongs to you, where you only write your business code. The technical part is in the
[core](https://github.com/orbelhq/rust-framework), which you install and never edit. With Orbel:

- Each part of your business, such as orders or products, has its own folder.
- In that folder, a page lists the rules in plain language, and the code follows them.
- Every file has a fixed place, so you always know where to look.
- A new project starts without installing a database. You can move to MySQL or PostgreSQL later, with one setting.
- You only get the features you turn on.
- One command checks your project before you publish it.

## Learning Orbel

The documentation lives on [orbelhq.com](https://orbelhq.com).

## Building with AI Agents

The project includes instructions for AI agents. They read your rules, write the code, and run the same checks as you.

## Contributing

Thank you for considering contributing to Orbel! The
[contribution guide](https://github.com/orbelhq/.github/blob/main/CONTRIBUTING.md) explains how to
help, and what we expect from a change.

## Code of Conduct

To keep the Orbel community welcoming to all, please read and respect the
[Code of Conduct](https://github.com/orbelhq/.github/blob/main/CODE_OF_CONDUCT.md).

## Security Vulnerabilities

Please do not open a public issue for a security problem: follow the
[security policy](https://github.com/orbelhq/rust-framework/security/policy).

## License

Orbel is open source software licensed under the [MIT license](LICENSE).

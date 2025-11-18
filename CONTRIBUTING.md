# Contributing to tinc-rs

Thank you for your interest in contributing to **tinc-rs**!

This project aims to be a modern, Rust-based reimplementation of the tinc 1.1 VPN daemon, with a focus on safety, observability, and integration with higher-level controllers like `web4tinc`.

This document describes how to work with the repository, coding conventions, and the recommended workflow.

## How to contribute

1. **Read the docs**

   Before starting any work, please read the design docs under `docs/`:

   - `00-overview.md`
   - `01-requirements-tinc-rs.md`
   - `02-architecture-tinc-rs.md`
   - `04-modules-and-crates.md`

   These files describe the goals, scope, and architecture.

2. **Discuss your idea (optional but recommended)**

   If you plan a larger change, open an issue or discussion describing:
   - What you want to implement or fix.
   - Why it is needed.
   - How you plan to approach it.

3. **Create a feature branch**

   ```bash
   git checkout -b feature/my-change
   ```

4. **Implement the change**

   - Follow the existing code structure and the guidance in `docs/`.
   - Keep changes focused and incremental.

5. **Add tests**

   - For new features: add unit tests and/or integration tests.
   - For bug fixes: add a test that reproduces the bug and then fix it.

   Run tests with:

   ```bash
   cargo test --all
   ```

6. **Run linters**

   Ensure code formatting and lints pass:

   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   ```

7. **Submit a pull request**

   - Describe what you changed and why.
   - Reference any related issues.
   - Mention any follow-up work that might be needed.

## Coding style

- Use **Rust 2021** edition.
- Use `cargo fmt` for formatting.
- Use `cargo clippy` to catch common issues.
- Avoid introducing `unsafe` unless absolutely necessary. If `unsafe` is required:
  - Isolate it in a small module.
  - Document the safety invariants clearly.

## Commit messages

Try to keep commit messages:

- Concise and descriptive (e.g., `core: implement basic state machine`).
- In the imperative mood (e.g., "Add", "Fix", "Implement").

When in doubt, a simple style is fine. Consistency matters more than strict rules.

## Documentation

If your change affects:

- Protocol behavior
- Public APIs
- Configuration formats

then you **must** update the relevant docs under `docs/`, especially:

- `03-protocol-compat-tinc11.md`
- `05-web4tinc-integration.md`
- `07-test-and-interop-plan.md`

## CI

When a CI pipeline is configured, it will typically:

- Run `cargo fmt --check`
- Run `cargo clippy -- -D warnings`
- Run `cargo test --all`

Make sure these steps pass locally before pushing.

## License

By contributing, you agree that your contributions may be licensed under the same license as the project (currently MIT), unless otherwise stated.

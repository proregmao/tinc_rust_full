# Development Workflow and CI

## 1. Local development workflow

1. **Clone the repository**

   ```bash
   git clone https://github.com/your-org/tinc-rs.git
   cd tinc-rs
   ```

2. **Read the core docs**

   - `docs/00-overview.md`
   - `docs/01-requirements-tinc-rs.md`
   - `docs/02-architecture-tinc-rs.md`
   - `docs/04-modules-and-crates.md`

3. **Pick a task**

   - A new feature or module.
   - A bug to fix.
   - A test or doc improvement.

4. **Create a feature branch**

   ```bash
   git checkout -b feature/my-change
   ```

5. **Implement the change**

   - Follow the module responsibilities in `docs/04-modules-and-crates.md`.
   - Keep changes small and focused.

6. **Add tests**

   - Add unit tests in the relevant crate.
   - If needed, add integration tests in `tests/`.

7. **Run formatting and lints**

   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   ```

8. **Run tests**

   ```bash
   cargo test --all
   ```

9. **Commit and push**

   - Write a clear commit message explaining the change.
   - Push the branch and open a pull request.

## 2. Code style

- Use Rust 2021 edition.
- Use `cargo fmt` for formatting.
- Use `cargo clippy` with `-D warnings` to keep the codebase clean.
- Avoid `unsafe` where possible; if necessary:
  - Isolate in small modules.
  - Document the safety invariants clearly.

## 3. Continuous Integration (CI)

A typical CI pipeline should:

1. Check out the repository.
2. Install Rust (stable).
3. Run:

   ```bash
   cargo fmt -- --check
   cargo clippy -- -D warnings
   cargo test --all
   ```

Example GitHub Actions workflow (pseudo-code):

```yaml
name: CI

on:
  push:
  pull_request:

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          override: true

      - name: Format
        run: cargo fmt --all -- --check

      - name: Clippy
        run: cargo clippy --all-targets --all-features -- -D warnings

      - name: Test
        run: cargo test --all
```

## 4. Testing infrastructure

- **Unit tests**:
  - For core logic: protocols, state machines, config parsing.
  - Should not require network or TUN devices.

- **Integration tests**:
  - For interactions between crates.
  - May spawn background tasks using tokio.

- **Interop tests (with classic tinc)**:
  - Will likely use Docker to:
    - Start classic tinc containers.
    - Start `tincd-rs`.
    - Check that traffic flows (e.g., via ping).

  The details are in `docs/07-test-and-interop-plan.md`.

## 5. Documentation updates

Whenever code changes:

- If protocol behavior changes, update:
  - `docs/03-protocol-compat-tinc11.md`
- If APIs change, update:
  - `docs/05-web4tinc-integration.md`
- If architecture or requirements change, update:
  - `docs/01-requirements-tinc-rs.md`
  - `docs/02-architecture-tinc-rs.md`

Keeping docs in sync with reality is critical for maintainability and for tools like code-generating AIs.

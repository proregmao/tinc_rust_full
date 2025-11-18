# Codex / Code-Generation Agent Playbook

> This document is specifically written for code-generation tools (e.g., Codex, other AI coding agents).

The goal is to help automated tools work **safely and effectively** in this repository.

## 1. General principles

- **Always read the relevant docs first**, especially:
  - `docs/00-overview.md`
  - `docs/01-requirements-tinc-rs.md`
  - `docs/02-architecture-tinc-rs.md`
  - `docs/04-modules-and-crates.md`
- **Prefer small, focused changes**:
  - Implement one feature or fix per change.
  - Avoid large refactors unless explicitly requested.
- **Add or update tests** for any non-trivial change.
- **Do not break the documented behavior** without updating the docs.

## 2. Repository assumptions

The repository is expected to follow this structure:

```text
tinc-rs/
  Cargo.toml
  crates/
    core/
    config/
    transport/
    crypto/
    device/
    api/
    observe/
  bins/
    tincd-rs/
    tincctl-rs/
  docs/
    00-overview.md
    01-requirements-tinc-rs.md
    02-architecture-tinc-rs.md
    03-protocol-compat-tinc11.md
    04-modules-and-crates.md
    05-web4tinc-integration.md
    06-dev-workflow-and-ci.md
    07-test-and-interop-plan.md
    08-codex-playbook.md
```

If the actual repository differs, first reconcile the discrepancy and update this document.

## 3. Typical task workflow

### 3.1 New feature or module

1. Identify the relevant design sections in `docs/`.
2. Open the corresponding crate (e.g., `crates/core`).
3. Implement new types/functions behind a clean public API.
4. Add unit tests to cover the new behavior.
5. Run:
   - `cargo fmt`
   - `cargo clippy -- -D warnings`
   - `cargo test --all`
6. Summarize the changes:
   - Files changed.
   - New APIs.
   - How to run the tests.

### 3.2 Bug fix

1. Understand the bug description or failing test.
2. Write a test that reproduces the bug (if one does not exist yet).
3. Fix the bug in the smallest reasonable change.
4. Run formatting, lints, and tests.
5. Summarize the fix and the test that covers it.

## 4. Interaction with documentation

- If a change affects:
  - Protocol behavior,
  - Public APIs,
  - Configuration formats,
  - Integration contracts (with web4tinc),

  then you **must** update the relevant docs:

  - `docs/03-protocol-compat-tinc11.md`
  - `docs/05-web4tinc-integration.md`
  - `docs/01-requirements-tinc-rs.md`
  - `docs/02-architecture-tinc-rs.md`

- Documentation changes should be clear and concise.
- Avoid leaving outdated or contradictory information.

## 5. Output format for automated agents

When a code-generation agent completes a task, it should produce a summary including:

1. **Files changed**
   - Example:
     - `crates/config/src/lib.rs`
     - `crates/config/tests/parser.rs`

2. **Key changes**
   - Example:
     - "Implemented parsing for `tinc.conf`."
     - "Added unit tests for `load_from_dir`."

3. **Test commands**
   - Example:
     - `cargo test -p config`
     - `cargo test --all`

4. **Test results**
   - Example:
     - "All tests passed."
     - Or, if some tests failed, describe which and why.

This helps human reviewers quickly understand and verify changes.

## 6. Things to avoid

- Do **not**:
  - Arbitrarily change the workspace or crate layout.
  - Introduce `unsafe` without clear justification and documentation.
  - Remove tests without a strong reason.
  - Make large, unrelated changes in one commit.

- If a large refactor is needed, it should be:
  - Clearly justified in an issue or design note.
  - Split into smaller, reviewable steps where possible.

## 7. License and attribution

- Any new code must be compatible with the project’s license (currently MIT, see `LICENSE`).
- Automated agents should not copy large chunks of code from incompatible sources.

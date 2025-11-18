# tinc-rs

A Rust-based reimplementation of the tinc 1.1 VPN daemon, designed to be:

- Protocol- and behavior-compatible with classic tinc where it matters.
- Safer (memory-safe, async, testable).
- Easier to integrate with a modern control plane (like `web4tinc`).
- Observable (metrics, structured logs, tracing).

> Status: **Design & scaffolding** – this repository currently contains documentation and a minimal Rust workspace skeleton. The actual VPN functionality still needs to be implemented following the docs under `docs/`.

## Project goals

- Implement a `tincd-rs` daemon that can interoperate with classic tinc 1.1 in common topologies (direct link, hub-and-spoke, simple NAT).
- Provide a clean Rust core with a clear state machine and protocol handling.
- Expose local HTTP/gRPC APIs for integration with `web4tinc` or other controllers.
- Prepare a foundation for future enhancements (improved NAT traversal, better routing, observability).

## Repository layout

```text
.
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── docs/
│   ├── 00-overview.md
│   ├── 01-requirements-tinc-rs.md
│   ├── 02-architecture-tinc-rs.md
│   ├── 03-protocol-compat-tinc11.md
│   ├── 04-modules-and-crates.md
│   ├── 05-web4tinc-integration.md
│   ├── 06-dev-workflow-and-ci.md
│   ├── 07-test-and-interop-plan.md
│   └── 08-codex-playbook.md
├── Cargo.toml                # Workspace definition
├── crates/
│   ├── core/
│   ├── config/
│   ├── transport/
│   ├── crypto/
│   ├── device/
│   ├── api/
│   └── observe/
└── bins/
    ├── tincd-rs/
    └── tincctl-rs/
```

See `docs/00-overview.md` for a high-level description of the goals and scope.

## Getting started

### Prerequisites

- Rust (stable, edition 2021)
- A Linux environment (for TUN support in the first iteration)
- `cargo` for building and testing

### Build

```bash
cargo build --all
```

### Test

```bash
cargo test --all
```

At this stage, tests will only cover basic scaffolding and config parsing once implemented.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for contribution guidelines and the recommended development workflow.

## License

This project is currently licensed under the MIT License. See [`LICENSE`](LICENSE) for details.

Note: if you intend to keep strict GPL compatibility with original tinc or ship a derivative work, you may choose to change this license to GPLv2 or a compatible license. Make sure to review legal implications before releasing binaries.

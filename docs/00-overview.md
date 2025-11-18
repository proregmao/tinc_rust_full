# Project Overview: tinc-rs + web4tinc

## 1. Purpose

This project aims to build a **Rust-based reimplementation of the tinc 1.1 VPN daemon** (`tinc-rs`), designed to work together with the existing **web4tinc** management platform.

In short:

- `tinc-rs` is a **new VPN core** that speaks (a subset of) the tinc 1.1 protocol.
- `web4tinc` is the **control plane / management UI** that configures and monitors nodes.

The main goals:

1. Provide a safer, more maintainable implementation of the tinc protocol.
2. Expose rich control and observability interfaces for higher-level orchestration.
3. Maintain interoperability with classic tinc 1.1 in the most common scenarios.

## 2. Scope

Included:

- A Rust daemon (`tincd-rs`) that can:
  - Create a TUN interface.
  - Establish encrypted tunnels to peers using the tinc protocol.
  - Announce and learn subnets from peers.
- A small CLI (`tincctl-rs`) for local inspection and control.
- Local APIs (HTTP/gRPC) so that `web4tinc` can:
  - Query runtime state.
  - Trigger reconnects / reloads.
- Documentation and test plans to verify interoperability with classic tinc 1.1.

Not included in the initial phase:

- A full replacement of all tinc features and platforms.
- Advanced routing protocols (BGP, NHRP, etc.).
- Complex QoS or traffic shaping.
- A complete web4tinc implementation (that is kept as a separate project).

## 3. Key design drivers

- **Safety and reliability**:
  - Memory-safe Rust implementation.
  - Clear separation between protocol logic and I/O.
  - Comprehensive tests and interoperability validation.

- **Observability**:
  - Structured logging.
  - Prometheus metrics.
  - Hooks for tracing.

- **Control-plane friendly**:
  - A well-defined local API that `web4tinc` or other controllers can use.
  - Clear node/peer/subnet state representation.

## 4. Architecture summary

At a high level:

```text
+-----------------------------+
|        web4tinc            |
| (control panel / API)      |
+-------------+--------------+
              |
              | HTTP/gRPC
              v
+-----------------------------+
|          tinc-rs            |
|  +-----------------------+  |
|  |  control layer        |  |
|  |  - config manager     |  |
|  |  - state machine      |  |
|  |  - protocol handler   |  |
|  +----------+------------+  |
|             |               |
|             v               |
|  +-----------------------+  |
|  |   transport layer     |  |
|  |   - UDP/TCP sockets   |  |
|  |   - NAT puncher       |  |
|  +----------+------------+  |
|             |               |
|             v               |
|  +-----------------------+  |
|  |   crypto layer        |  |
|  +----------+------------+  |
|             |               |
|             v               |
|  +-----------------------+  |
|  |   device layer        |  |
|  |   - TUN interface     |  |
|  +-----------------------+  |
+-----------------------------+
```

More details are in:

- `01-requirements-tinc-rs.md`
- `02-architecture-tinc-rs.md`
- `04-modules-and-crates.md`

## 5. Success criteria

The project is considered successful when:

- `tincd-rs` can interoperate with classic tinc 1.1 in:
  - Simple two-node direct link.
  - Three-node hub-and-spoke with relay.
  - Basic NAT scenarios (e.g., cone NAT).
- A single node can manage tens of peers and stay stable for at least 72 hours in testing.
- `web4tinc` (or a similar controller) can integrate via the local API to:
  - Query status.
  - Trigger maintenance actions.
  - Collect metrics.

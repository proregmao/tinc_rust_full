# Modules and Crates Layout

## 1. Workspace structure

The repository uses a **Cargo workspace** to organize the code into multiple crates:

```text
tinc-rs/
  Cargo.toml          # Workspace definition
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
    ...
```

Each crate has a clear responsibility and minimal dependencies on others.

## 2. Crate responsibilities

### 2.1 `core`

- Protocol and state machine core, independent of concrete I/O.
- Defines domain types such as:
  - `Node`, `Peer`, `Subnet`.
  - `ConnectionState` and events.
- Implements:
  - Control message parsing and generation.
  - Peer state transitions.
  - Subnet table updates.

It should not depend directly on tokio or OS-specific features.

### 2.2 `config`

- Responsible for loading and parsing configuration:
  - `tinc.conf`
  - `hosts/*`
- Provides:
  - `load_from_dir(path: &Path) -> Result<Config, Error>`
  - `Config` containing:
    - Node identity (name, keys).
    - Known peers and their addresses.
    - Local subnets.
- Should be forgiving:
  - Ignore unknown or unsupported fields where possible.
  - Report errors clearly when critical information is missing.

### 2.3 `transport`

- Handles UDP/TCP networking and NAT traversal.
- Responsibilities:
  - Open and manage sockets.
  - Receive raw packets and forward them to the control layer.
  - Send packets given by the control layer.
  - Implement NAT punching strategies and track results.
- Uses **tokio** for async I/O.
- Exposes an async API, e.g.:
  - `send_to(peer_id, bytes)`
  - `next_event() -> TransportEvent`

### 2.4 `crypto`

- Provides cryptographic primitives behind a small abstraction:
  - `CryptoProvider` trait.
  - Functions for:
    - Key generation.
    - Session key derivation.
    - Symmetric encryption and decryption.
    - Message authentication.
- Hides specific algorithm details so that:
  - We can align with tinc 1.1 where needed.
  - We can upgrade or swap algorithms later.

### 2.5 `device`

- Integrates with OS-level virtual networking:
  - **TUN** interface (initially Linux only).
- Exposes async read/write operations:
  - `read_packet() -> Vec<u8>`
  - `write_packet(&[u8])`
- Provides a unified interface for the control/transport layer.

### 2.6 `api`

- Implements the local API for integration with `web4tinc` and other tools.
- Likely exposes:
  - HTTP endpoints (e.g., via `axum`, `warp`, or `hyper`).
  - Or gRPC endpoints (e.g., via `tonic`).
- Endpoints:
  - `GET /status`
  - `POST /reload`
  - `POST /peers/{name}/reconnect`
  - `GET /metrics` (or delegate metrics to `observe`).

### 2.7 `observe`

- Wraps logging and metrics setup:
  - Initialize `tracing` subscriber.
  - Register Prometheus metrics.
- Provides helper functions/macros for:
  - Emitting structured logs.
  - Updating counters/gauges/histograms.

## 3. Binaries

### 3.1 `tincd-rs` (daemon)

- Main VPN daemon.
- Responsibilities:
  - Parse CLI arguments (e.g., config directory, API address).
  - Initialize all crates:
    - Load config.
    - Create TUN device.
    - Open sockets.
    - Start control/state machine.
    - Start API server.
  - Handle shutdown signals.

### 3.2 `tincctl-rs` (CLI)

- A small CLI for local control, e.g.:
  - Show status.
  - Trigger reload.
  - Trigger reconnect to a peer.
- Internally talks to the local API of `tincd-rs`.

## 4. Dependencies

- Common:
  - `tokio` for async runtime.
  - `tracing` for logs.
  - `serde` / `serde_json` for serialization.
- API:
  - HTTP framework (`axum`/`warp`/`hyper`) or gRPC (`tonic`).
- Crypto:
  - RustCrypto crates or `ring` (to be decided and implemented behind an abstraction).

Exact dependency versions will be specified in each crate’s `Cargo.toml`.

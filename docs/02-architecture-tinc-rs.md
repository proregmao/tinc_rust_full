# Architecture: tinc-rs

## 1. High-level architecture

```text
+-----------------------------+
|          tinc-rs            |
+-----------------------------+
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

- The **control layer** keeps track of nodes, peers, subnets, and connection states.
- The **transport layer** owns the sockets and performs NAT traversal, sending and receiving raw packets.
- The **crypto layer** provides key generation and encryption/decryption primitives.
- The **device layer** integrates with OS-level TUN interfaces.

## 2. Control layer

Responsibilities:

- Manage configuration:
  - Load from config directory.
  - Apply configuration to runtime state.
- Maintain a **state machine** per peer:
  - States: `INIT`, `CONNECTING`, `HANDSHAKE`, `ESTABLISHED`, `FAILED`, etc.
- Handle protocol messages:
  - Version/feature negotiation.
  - Node authentication.
  - Subnet announcements and withdrawals.
  - Keepalive / ping messages.

The control layer should be largely independent from I/O, interacting with transport and device via async channels and traits.

## 3. Transport layer

Responsibilities:

- Open and manage UDP/TCP sockets.
- Receive packets from the network and deliver them to the control layer.
- Send packets provided by the control layer to remote peers.
- Implement a **NAT puncher**:
  - Attempt different address/port combinations.
  - Track which source/destination pairs work.
  - Expose results and status back to the control layer.

Internally, this layer uses the **tokio** runtime and async I/O facilities.

## 4. Crypto layer

Responsibilities:

- Provide a **CryptoProvider** abstraction for:
  - Key generation.
  - Session key derivation.
  - Symmetric encryption/decryption.
  - Message authentication.
- Hide the concrete cryptographic implementation behind a small interface so that:
  - Algorithms can be changed/updated in the future.
  - Testing is easier (e.g., mock crypto for non-sensitive test cases).

For interoperability with classic tinc, the crypto layer must implement whatever algorithms tinc 1.1 uses for handshake and tunnel encryption, at least as an option.

## 5. Device layer

Responsibilities:

- Create/manage a **TUN** device.
- Expose async read/write operations on raw IP packets.
- Provide a small API such as:
  - `read_packet() -> Vec<u8>`
  - `write_packet(&[u8])`

Initially, only Linux TUN is required. The design should allow additional backends.

## 6. API layer (integration with web4tinc)

Responsibilities:

- Expose a local HTTP or gRPC interface for:
  - `GET /status` – runtime state (node, peers, subnets).
  - `POST /reload` – reload configuration.
  - `POST /peers/{name}/reconnect` – trigger reconnect to a peer.
  - `GET /metrics` – Prometheus metrics.

This layer will be implemented in the `api` crate and run as a separate async task.

## 7. Concurrency model

- Use the **tokio** runtime.
- Recommended task split:
  - A task for TUN I/O.
  - A task for network I/O (UDP/TCP).
  - A task (or tasks) for control/state machine.
  - A task for API serving.

Use async channels to exchange messages between tasks and avoid heavy locking.

## 8. Configuration and deployment model

- The main binary (`tincd-rs`) is configured with:
  - Command-line flags for config directory, API address, etc.
  - A configuration directory compatible with tinc where possible.

The binary is expected to run as a long-lived system service (e.g., systemd), supervised by the OS.

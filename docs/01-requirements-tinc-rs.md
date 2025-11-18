# Requirements: tinc-rs

## 1. Functional requirements

### 1.1 Basic VPN functionality

- Create and manage a **TUN** virtual network interface.
- Support **IPv4** tunneling initially (IPv6 can be added later).
- Establish encrypted tunnels between nodes (peers).
- Forward IP packets between peers based on subnet announcements.
- Support **mesh** and **hub-and-spoke** topologies.

### 1.2 Protocol compatibility (tinc 1.1)

- Be able to **interoperate with classic tinc 1.1** in the following ways:
  - Perform handshake/negotiation with a classic tinc node.
  - Establish a secure tunnel and exchange data.
  - Announce and learn subnets via control messages.
- Support reading existing `tinc.conf` and `hosts/*` files where feasible.
- Emit host files that a classic tinc node can understand.

### 1.3 NAT traversal

- Implement tinc-style **UDP-based NAT traversal**:
  - Use UDP for data transport.
  - Attempt to punch holes through NAT by exchanging packets between peers.
  - Fallback to relay nodes when direct traversal fails.
- Track a coarse-grained **NAT type** per peer (e.g., `unknown`, `cone-like`, `hard`).
- Design the NAT logic with extension points for future improvements.

### 1.4 Integration with web4tinc

- Expose a local **HTTP or gRPC API** that allows a controller (such as web4tinc) to:
  - Query node/peer/subnet status.
  - Trigger configuration reload.
  - Trigger peer reconnect.
- Support configuration via:
  - Local config directory (compatible with tinc layout).
  - Remote configuration (JSON/YAML) in a later phase.

### 1.5 Observability

- Provide **Prometheus metrics**, including but not limited to:
  - Active peers.
  - Bytes in/out per tunnel.
  - Handshake success/failure counts.
  - NAT punch attempts/success counts.
- Provide **structured logs** (e.g., JSON) with:
  - Connection lifecycle events.
  - Error conditions and timeouts.
  - Key protocol events (handshakes, subnet updates).

## 2. Non-functional requirements

- **Memory safety**:
  - Prefer safe Rust.
  - Any `unsafe` code must be isolated and well-documented.

- **Performance**:
  - Initial implementations should be reasonably efficient, but not over-optimized.
  - Over time, aim to be at least comparable to classic tinc in typical scenarios.

- **Testability**:
  - Clear separation between protocol logic and I/O for unit testing.
  - Integration tests for networking and interoperability with classic tinc.

- **Portability**:
  - Initial focus on Linux (TUN).
  - Design code such that adding other platforms later is feasible.

## 3. Out of scope for initial version

- Implementing **all** features and platforms supported by classic tinc.
- Advanced routing integrations (e.g., BGP, NHRP).
- Full-blown ACL and traffic policy engine.
- L2 TAP/bridge mode (may be added later; initial focus on L3/TUN).

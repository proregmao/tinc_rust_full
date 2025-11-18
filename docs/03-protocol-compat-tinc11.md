# Protocol Compatibility with tinc 1.1

> This document is a practical guide for implementing interoperability with classic tinc 1.1.  
> It is **not** a full re-specification of the official tinc protocol.

## 1. Node identity and configuration

In classic tinc:

- Each node has a **name** (string).
- Each node has a **long-term key pair**.
- Configuration is split into:
  - `tinc.conf` – global settings (e.g., Name, ConnectTo).
  - `hosts/<NodeName>` – per-node configuration, including:
    - `Address` (IP/port)
    - `Subnet` (CIDRs for this node)
    - Public key
    - Additional options

Requirements for tinc-rs:

- Parse existing `tinc.conf` and `hosts/*` files where feasible.
- Store equivalent configuration in Rust structures.
- Be able to emit host files that classic tinc can read.
- Respect at least the following fields:
  - Node `Name`
  - `Address` / `Port`
  - `Subnet`
  - Public key data

## 2. Control connection establishment

A typical flow in tinc:

1. Node A discovers node B from configuration (`ConnectTo = B`).
2. Node A opens a **TCP connection** to B (using the configured Address/Port).
3. Nodes exchange version and capability information.
4. Nodes authenticate each other and negotiate keys.
5. Nodes establish a control channel to exchange network information.

Requirements for tinc-rs:

- Implement a compatible handshake on TCP to establish the control connection.
- Accept incoming connections from classic tinc nodes.
- When acting as a client, connect to classic tinc nodes using the same addressing model.
- Perform version/feature exchange in a way that does not break classic tinc:
  - For example, declare compatible version numbers or feature flags while still allowing extensions.

## 3. Key exchange and authentication

Classic tinc uses public-key cryptography and session keys:

- Nodes authenticate via their long-term keys.
- They negotiate per-session keys for encrypting data.
- The exact algorithms depend on tinc version and configuration.

Requirements for tinc-rs:

- Implement key exchange and authentication sufficiently compatible with tinc 1.1 to:
  - Validate the identity of a peer using its host file/public key.
  - Establish a shared session key for data encryption.
- Carefully map existing tinc algorithms to Rust (via `crypto` crate).
- Keep the crypto implementation flexible for future changes (e.g., alternative cipher suites).

## 4. Subnet announcements and routing

- Each node can declare one or more `Subnet` entries.
- These are shared over the control channel so that nodes learn how to route traffic.

Requirements for tinc-rs:

- Parse and store local subnets from configuration.
- Use control messages to:
  - Announce local subnets to peers.
  - Learn remote subnets announced by peers.
  - Withdraw subnets when nodes leave or configuration changes.
- Maintain a local **subnet table** used for forwarding decisions:
  - Given a destination IP, determine which peer to send to.

## 5. UDP transport and NAT traversal

- Classical tinc uses **UDP** to transport encrypted data packets.
- For nodes behind NAT, UDP hole punching is used:
  - Nodes exchange packets via known addresses to create NAT mappings.
  - If direct traversal fails, traffic can be relayed via intermediate nodes.

Requirements for tinc-rs:

- Implement UDP-based data transport with a compatible packet layout.
- Implement basic tinc-style NAT traversal:
  - Use the configured addresses and ports to send/receive initial packets.
  - Remember successful (IP, port) combinations and prefer them.
  - Fall back to relay nodes when direct traversal does not work.

NAT behavior can be refined over time, but the initial implementation must be able to:

- Handle simple cone NATs.
- Use relays when direct traversal is not possible.

## 6. Keepalive and reconnection

- Tinc uses periodic messages (ping/keepalive) to detect dead connections.
- On timeout, it reconnects or marks peers as unreachable.

Requirements for tinc-rs:

- Send periodic keepalive messages on established connections.
- Track timeouts and reconnection attempts.
- Update peer state accordingly (e.g., `ESTABLISHED` → `FAILED` → `CONNECTING`).
- Expose state transitions to logs and the local API for debugging and visualization.

## 7. Behavior vs. exact implementation

- tinc-rs does **not** need to replicate every internal implementation detail of classic tinc.
- It **must** match the externally observable behavior that affects interoperability:
  - On-the-wire message format and order (within reasonable tolerances).
  - Key protocol transitions (handshake, subnet updates, etc.).
  - Error handling that does not break classic tinc peers.

To manage this, tests should:

- Capture packet traces (`pcap`) in simple scenarios.
- Compare tinc-rs behavior to classic tinc behavior.
- Allow some flexibility (e.g., timing differences), but not protocol violations.

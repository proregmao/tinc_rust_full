# Test and Interoperability Plan

## 1. Test categories

1. **Unit tests**
   - Validate small units of logic:
     - Protocol message parsing and encoding.
     - State machine transitions.
     - Configuration parsing.

2. **Integration tests**
   - Validate interactions between crates and modules:
     - Core + transport + crypto.
     - Core + device.
     - API + core.

3. **Interoperability tests with classic tinc**
   - Validate that `tinc-rs` can interoperate with the C implementation:
     - Direct connections.
     - Hub-and-spoke.
     - Simple NAT scenarios.

4. **NAT and relay tests**
   - Use simulated NAT environments to verify:
     - Direct UDP traversal.
     - Fallback to relay nodes.

5. **Stability and longevity tests**
   - Long-running tests with multiple nodes:
     - Measure memory usage.
     - Count reconnections.
     - Detect leaks or deadlocks.

## 2. Interoperability scenarios

### 2.1 Simple direct link

Topology:

- `nodeA` (tinc-rs)
- `nodeB` (classic tinc)

Plan:

- Configure both nodes to know each other.
- Bring TUN interfaces up.
- Verify:
  - `ping` from A to B over the TUN network.
  - Control logs show successful handshake and subnet exchange.

### 2.2 Three-node relay (hub-and-spoke)

Topology:

- `nodeA` (tinc-rs)
- `nodeB` (classic tinc)
- `nodeC` (classic tinc, hub/relay)

Plan:

- A and B connect to C.
- A and B **do not** connect directly.
- Verify:
  - `ping` from A to B passes through C.
  - C sees traffic for both A and B.
  - A and B only see one neighbor each (C).

### 2.3 NAT scenarios

Use Docker/iptables or a virtualization environment to simulate:

1. A behind NAT (cone), B on public IP.
2. Both A and B behind NAT (cone).
3. A or B behind more restrictive NAT (where relay might be needed).

Verify:

- For cone NATs:
  - Direct UDP traversal works in most cases.
- For more restrictive NATs:
  - Relay node can be used to pass traffic.

## 3. NAT test matrix (simplified)

| Scenario | Node A       | Node B       | Expected outcome                         |
|----------|-------------|-------------|------------------------------------------|
| 1        | Public      | Public      | Direct link must succeed                 |
| 2        | NAT (cone)  | Public      | Direct link usually succeeds             |
| 3        | NAT (cone)  | NAT (cone)  | Direct link or relay, after some tries   |
| 4        | NAT (symmetric) | Public  | Likely needs relay                       |
| 5        | NAT (symmetric) | NAT (sym)| Almost always needs relay                |

Note: For MVP, supporting scenarios 1–3 is the main goal.

## 4. Stability testing

- Launch a small mesh (e.g., 5–10 nodes).
- Have them exchange periodic traffic (pings or small flows).
- Run for at least 72 hours.
- Observe:
  - Logs for errors.
  - Metrics for reconnection events.
  - Memory and CPU usage (should remain stable).

## 5. Test automation

- Use `cargo test` for unit/integration tests.
- For interop/NAT tests:
  - Use a script (e.g., `scripts/run-interop-tests.sh`) to:
    - Start Docker containers for classic tinc nodes.
    - Start `tincd-rs`.
    - Run checks (ping, etc.).
    - Collect logs and pcap files for debugging.

The script and any helper configs should be kept under `tests/` or `scripts/`.

## 6. Acceptance criteria

- All unit and integration tests pass.
- Interop tests:
  - Direct link and hub-and-spoke tests pass reliably.
  - At least one NAT scenario works with direct traversal.
  - For more complex NATs, relay is used successfully.
- Long-running tests show no significant memory leaks or instability.

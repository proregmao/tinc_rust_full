# Integration with web4tinc

## 1. Overall idea

`web4tinc` is a higher-level control plane and management UI.  
`tinc-rs` is a local VPN daemon on each node.

The integration is done via a local API exposed by `tinc-rs`, which `web4tinc` can call to:

- Inspect runtime state.
- Trigger control actions (reload, reconnect).
- Collect metrics for visualization.

## 2. Local API endpoints

> Implementation detail (HTTP vs gRPC) can be chosen later. The interface described here is logical.

### 2.1 `GET /status`

Returns a JSON description of the node’s current status.

Example:

```json
{
  "node_name": "node-01",
  "version": "0.1.0",
  "uptime_sec": 12345,
  "peers": [
    {
      "name": "node-02",
      "state": "ESTABLISHED",
      "last_rtt_ms": 12,
      "bytes_in": 102400,
      "bytes_out": 204800,
      "nat_type": "cone"
    }
  ],
  "subnets": [
    {"cidr": "10.0.1.0/24", "owner": "node-01"}
  ]
}
```

The exact fields can evolve, but should always be:

- Machine-readable.
- Backwards-compatible where possible.

### 2.2 `POST /reload`

Triggers a configuration reload.

Behavior:

- Re-read the config directory (e.g., `tinc.conf`, `hosts/*`).
- Apply changes:
  - Node identity changes (if any).
  - New/removed peers.
  - Subnet changes.
- Return a JSON result:

```json
{
  "status": "ok",
  "message": "Configuration reloaded"
}
```

or

```json
{
  "status": "error",
  "message": "Failed to parse config: ..."
}
```

### 2.3 `POST /peers/{name}/reconnect`

Force a reconnect to a specific peer.

- Useful for manual troubleshooting or control-plane driven health checks.
- The daemon schedules a reconnection attempt in its state machine.

Response example:

```json
{
  "status": "ok",
  "peer": "node-02",
  "action": "reconnect-scheduled"
}
```

### 2.4 `GET /metrics`

Expose **Prometheus metrics** in text format.

Example metrics:

- `tinc_rs_peers_total`
- `tinc_rs_peer_state{peer="node-02",state="established"} 1`
- `tinc_rs_tunnel_bytes_in_total{peer="node-02"} 102400`
- `tinc_rs_tunnel_bytes_out_total{peer="node-02"} 204800`
- `tinc_rs_handshake_failures_total`
- `tinc_rs_nat_punch_attempts_total`
- `tinc_rs_nat_punch_success_total`

`web4tinc` can either scrape `/metrics` directly, or a central Prometheus instance can do that.

## 3. Configuration synchronization modes

Two main modes are envisioned:

### 3.1 Local file mode (initial)

- `tinc-rs` loads configuration from local files in a directory (tinc-style layout).
- `web4tinc` is responsible for distributing and updating these files:
  - Ansible, rsync, or any configuration management tool.
- `web4tinc` triggers a reload via `POST /reload` after updates.

Pros:

- Simple, compatible with existing flows.
- `tinc-rs` only needs to know how to read local files.

### 3.2 Remote configuration mode (future)

- `tinc-rs` periodically **pulls** configuration from web4tinc, or:
  - web4tinc **pushes** configuration via a dedicated endpoint (e.g., `POST /config`).
- Configuration format could be JSON or YAML, mapped internally to the same `Config` type.

This mode allows dynamic changes without external file sync tools.

## 4. Status reporting to web4tinc

`web4tinc` can build its own picture of the network using:

- Periodic polling of `GET /status`.
- Metrics from `/metrics`.
- Logs (if shipped to a central logging system).

Future enhancements might include:

- WebSocket or streaming gRPC for event-driven updates (e.g., peer up/down, subnet changes).

## 5. Security considerations

- The local API should be **protected**:
  - Bind to localhost by default.
  - Optionally support TLS and authentication if exposed on a network interface.
- `web4tinc` and `tinc-rs` should share a trust mechanism:
  - Local-only is simplest.
  - Remote management requires mutual TLS or another strong form of authentication.

These details will be specified in the implementation phase.

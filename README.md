<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="360">

**A fast BGP-4 daemon written in Blood.**

[Blood](https://blood-lang.org) · [Get started](#get-started) · [Examples](#examples) · [Control API](#control-api) · [Benchmarks](#benchmarks) · [Repository](#repository)

</div>

> [!WARNING]
> **BloodyBGP is experimental and built on pre-alpha Blood (`0.0.21`), with no backward compatibility yet.**
> It is not a full drop-in replacement for RustyBGP and lacks production hardening, route-policy engines, and kernel FIB integration. **Do not use it in production.**

BloodyBGP is a core RFC 4271 BGP-4 routing daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to native code with no garbage collector and no `unsafe` blocks.

- **RFC 4271 wire codec.** Encodes and decodes `OPEN`, `UPDATE`, `KEEPALIVE`, and `NOTIFICATION`, including IPv4 CIDR prefixes (`/0`–`/32`), extended-length path attributes, and 4-byte ASNs (RFC 6793).
- **Deterministic FSM.** Pure event-driven state machine (`Idle` → `Connect`/`Active` → `OpenSent` → `OpenConfirm` → `Established`) with `OPEN` validation, hold-time negotiation, and `NOTIFICATION` generation.
- **7-step best-path selection.** Adj-RIB-In and Loc-RIB implementing RFC 4271 §9.1.2.2 tie-breakers (`LOCAL_PREF`, `AS_PATH` with `AS_SET = 1`, `ORIGIN`, `MED`, eBGP vs iBGP, router-id, peer IP), AS-loop filtering, eBGP prepending/next-hop rewrite, and iBGP split-horizon.
- **Zero-socket tests.** The HTTP API and two-speaker BGP-4 wire convergence tests run entirely in memory without opening sockets or binding ports.
- **HTTP/JSON control API.** Built on Blood's first-party `http.App` for managing peers and inspecting or injecting Loc-RIB routes.
- **Capability-scoped dependencies.** `package.blood` explicitly grants only the host capabilities `http` and its transitive packages need.

## Get started

Install [Blood](https://github.com/anomalyco/blood) if you don't have it yet, then clone and run BloodyBGP:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh &&
  sh install.sh
export PATH="$HOME/.blood/bin:$PATH"

git clone https://github.com/VahidTa/bloodybgp && cd bloodybgp
blood pkg lock
blood check
blood test
blood run
```

| Variable | Default | Description |
|---|---|---|
| `BLOODYBGP_AS` | `65001` | Local AS number |
| `BLOODYBGP_ROUTER_ID` | `1.1.1.1` | BGP Identifier (IPv4) |
| `BLOODYBGP_PORT` | `1790` | BGP-4 TCP listen port |
| `BLOODYBGP_HTTP_PORT` | `8080` | HTTP control API port |

## Examples

### Encode and decode a BGP-4 UPDATE

`encode_message` and `decode_message` operate on raw bytes with no sockets, supporting both 2-byte (`AS_TRANS`) and 4-byte `AS_PATH` encoding.

```rust
let upd: UpdateMessage = UpdateMessage {
    withdrawn: [parse_prefix("198.51.100.0/24")?],
    attrs: [
        .Origin(.Igp),
        .AsPath([AsPathSegment { is_set: false, asns: [65002u32, 4200000099u32] }]),
        .NextHop(parse_ipv4("192.0.2.2")?),
        .Med(50u32),
        .LocalPref(200u32),
        .Communities([parse_community("65002:100")?]),
    ],
    nlri: [parse_prefix("203.0.113.0/24")?],
}

let buf: std.bytes.Bytes = std.bytes.Bytes.new()
encode_message(.Update(upd.clone()), true, mut buf)
let (decoded, consumed): (BgpMessage, u64) = decode_message(buf.view_of(), true)?
assert consumed == buf.len()
```

### Run a two-speaker BGP-4 session without sockets

`exchange_wire_messages` encodes every message to RFC 4271 wire bytes and decodes it on the receiving speaker, exercising the full FSM, capability negotiation, and Loc-RIB convergence in memory.

```rust
let a_open: Vec<BgpMessage> = a.on_peer_connected(ip_b, 10u64)
let b_open: Vec<BgpMessage> = b.on_peer_connected(ip_a, 10u64)

let b_ka: Vec<BgpMessage> = exchange_wire_messages(mut a, ip_a, mut b, ip_b, a_open, true, 20u64)
let a_ka: Vec<BgpMessage> = exchange_wire_messages(mut b, ip_b, mut a, ip_a, b_open, true, 20u64)

let _ = exchange_wire_messages(mut a, ip_a, mut b, ip_b, a_ka, true, 30u64)
let a_out: Vec<BgpMessage> = exchange_wire_messages(mut b, ip_b, mut a, ip_a, b_ka, true, 30u64)
let _ = exchange_wire_messages(mut a, ip_a, mut b, ip_b, a_out, true, 40u64)

assert a.status().established_count == 1u64
assert b.rib.best_path(parse_prefix("198.51.100.0/24")?) is .Some(_)
```

### Test the HTTP control API in memory

`provide` swaps the clock and mounts `ApiApp` directly for `http.call`, testing routing, JSON serialization, and error codes without binding a port.

```rust
let store = std.sync.Shared.new_mutex<DaemonState>(mk_test_daemon(65001u32, "1.1.1.1")?)
provide { std.sys.Clock.Fixed, ApiApp(move store) } {
    let added = http.call(
        http.Method.Post,
        "/peers",
        "Content-Type: application/json\r\n",
        r#"{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}"#,
    )
    assert added.status == 201u16

    let global = http.call(http.Method.Get, "/global")
    assert global.status == 200u16
}
```

## Control API

| Method | Path | Description |
|---|---|---|
| `GET` | `/` | API metadata and endpoint list |
| `GET` | `/global` | Local AS, router ID, peer counts, and RIB counts |
| `GET` | `/peers` | List configured peers and FSM state |
| `POST` | `/peers` | Add a peer (`201`, `400` invalid input, `409` duplicate) |
| `DELETE` | `/peers/{ip}` | Remove a peer and withdraw its routes (`204`, `404` missing) |
| `GET` | `/rib` | List Loc-RIB best paths |
| `POST` | `/rib` | Inject a local IPv4 route (`201`, `400` invalid prefix/next-hop) |
| `DELETE` | `/rib` | Withdraw a local IPv4 route (`204`, `404` missing) |

```sh
curl http://127.0.0.1:8080/global
curl -X POST http://127.0.0.1:8080/peers -H "Content-Type: application/json" \
  -d '{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}'
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24","next_hop":"192.0.2.1","communities":["65001:100"]}'
curl http://127.0.0.1:8080/rib
```

## Benchmarks

Measured on **Apple M1 (`arm64`)** comparing `bloodybgp` (`blood 0.0.21 --release`) against [`osrg/rustybgp`](https://github.com/osrg/rustybgp) (`rustybgp-packet` + `rustybgp-table`, `rustc 1.100.1 --release`, `lto = true`). Because `rustybgp-kernel` requires Linux (`rtnetlink`), the macOS comparison benchmarks the wire codec and RIB crates head-to-head on identical **91-byte** RFC 4271 frames and **10,000 `/24` prefixes × 2 peers** (median of 3 runs after warmup).

| Workload | BloodyBGP (Blood) | RustyBGP (Rust) | Comparison |
|---|---:|---:|---|
| **UPDATE decode** (500k ops, 91 B) | **70.40 ms** (`140.8 ns/op`, 7.10M/s) | 177.68 ms (`355.4 ns/op`, 2.81M/s) | **BloodyBGP 2.52× faster** |
| **UPDATE encode** (500k ops, 91 B) | 75.34 ms (`150.6 ns/op`, 6.64M/s) | **65.57 ms** (`131.1 ns/op`, 7.63M/s) | RustyBGP 1.15× faster |
| **RIB insert** (20k paths, 10k × 2 peers) | 6.92 ms (`346.1 ns/op`, 2.89M/s) | **2.93 ms** (`146.6 ns/op`, 6.82M/s) | RustyBGP 2.36× faster |
| **RIB withdraw** (20k paths, 2 peer drops) | 2.14 ms (`106.8 ns/op`, 9.36M/s) | **1.13 ms** (`56.6 ns/op`, 17.68M/s) | RustyBGP 1.89× faster |
| **Release binary size** | **230 KB** | 631 KB | **BloodyBGP 2.74× smaller** |
| **Peak RSS** (`/usr/bin/time -l`) | **10.99 MB** | 21.74 MB | **BloodyBGP 1.98× lower** |

- **Decode trade-off.** `bloodybgp` runs a lean single-pass parser over `std.bytes.Reader`, while `rustybgp` allocates an `FnvHashSet` per UPDATE for RFC 7606 duplicate-attribute tracking, sorts/dedups `PathAttributes`, and wraps them in `Arc`.
- **RIB data structures.** `bloodybgp` keys its RIB as `Map<str, Vec<Path>>` and clones `Path` structs on insert/sort, whereas `rustybgp-table` uses typed prefix keys, `Arc<PathAttributes>`, and an `IdAllocator`.
- **Overflow checks.** Blood keeps checked integer overflow enabled in `--release` by default; despite that, sequential wire encoding stays within `1.15×` of Rust.

## Repository

| File | Contents |
|---|---|
| [`package.blood`](package.blood) | Package manifest and capability grants |
| [`packet.blood`](packet.blood) | RFC 4271 wire codec, IPv4/CIDR helpers, and 4-byte ASN support |
| [`table.blood`](table.blood) | Adj-RIB-In, Loc-RIB, 7-step best-path selection, and split-horizon |
| [`fsm.blood`](fsm.blood) | RFC 4271 peer Finite State Machine |
| [`daemon.blood`](daemon.blood) | Shared daemon state, TCP speaker loop, and wire exchange helper |
| [`api.blood`](api.blood) | HTTP/JSON control API built on `http.App` |
| [`main.blood`](main.blood) | Daemon entrypoint and environment configuration |
| [`packet_tests.blood`](packet_tests.blood) | Wire round-trip, stream framing, and decode error tests |
| [`table_tests.blood`](table_tests.blood) | Best-path tie-breakers, AS-loop filtering, and failover tests |
| [`fsm_tests.blood`](fsm_tests.blood) | State transition, `OPEN` validation, and timer error tests |
| [`api_tests.blood`](api_tests.blood) | In-memory HTTP API and two-speaker convergence tests |

## Issues and license

Bug reports and ideas are welcome in [issues](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

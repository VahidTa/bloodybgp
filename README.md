<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 daemon written in Blood.**

[Features](#features) · [Get started](#get-started) · [Examples](#examples) · [Control API](#control-api) · [Benchmarks](#benchmarks) · [Repository](#repository)

</div>

> [!WARNING]
> **BloodyBGP is experimental.** It uses pre-alpha [Blood](https://github.com/anomalyco/blood) (`0.0.21`), which does not guarantee backward compatibility before 1.0.
> BloodyBGP does not include a route-policy engine or kernel FIB integration. **Do not use BloodyBGP in production.**

BloodyBGP is a core RFC 4271 BGP-4 routing daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to native code without a garbage collector or `unsafe` blocks.

## Contents

- [Features](#features) — What BloodyBGP implements today
- [Get started](#get-started) — How to install Blood, test, and run the daemon
  - [Configuration](#configuration) — Environment variables and defaults
- [Examples](#examples) — Wire codec, socketless BGP session, and in-memory API tests
- [Control API](#control-api) — HTTP/JSON endpoints and `curl` commands
- [Benchmarks](#benchmarks) — Speed, binary size, and memory vs RustyBGP
- [Repository](#repository) — Source files and test suites
- [Issues and license](#issues-and-license) — Bug reports and MIT license

## Features

- **RFC 4271 wire codec ([`packet.blood`](packet.blood)).** Encodes and decodes `OPEN`, `UPDATE`, `KEEPALIVE`, and `NOTIFICATION`. Supports IPv4 CIDR prefixes (`/0`–`/32`), extended-length attributes, and 4-byte ASNs (RFC 6793).
- **Deterministic state machine ([`fsm.blood`](fsm.blood)).** Runs pure event-driven transitions from `Idle` to `Established`. Validates `OPEN` messages, negotiates hold timers, and emits `NOTIFICATION` errors.
- **7-step best-path selection ([`table.blood`](table.blood)).** Stores Adj-RIB-In and Loc-RIB entries. Applies all RFC 4271 §9.1.2.2 tie-breakers (`LOCAL_PREF`, `AS_PATH` with `AS_SET = 1`, `ORIGIN`, `MED`, eBGP over iBGP, router ID, peer IP). Filters AS loops, prepends eBGP AS paths, rewrites eBGP next hops, and enforces iBGP split-horizon.
- **Socketless tests ([Examples](#examples)).** Runs HTTP API tests and two-speaker BGP-4 wire tests in memory. Opens no sockets and binds no ports.
- **HTTP/JSON control API ([Control API](#control-api)).** Uses Blood's first-party `http.App` layer to manage peers and inspect, inject, or withdraw Loc-RIB routes.
- **Explicit capability grants ([`package.blood`](package.blood)).** Grants only the host capabilities that `http` and its dependencies require.

## Get started

### 1. Install Blood

Install the [Blood](https://github.com/anomalyco/blood) compiler if it is not on your machine:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh &&
  sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
```

### 2. Clone, test, and run BloodyBGP

```sh
git clone https://github.com/VahidTa/bloodybgp && cd bloodybgp
blood pkg lock
blood check
blood test
blood run
```

See [Configuration](#configuration) to change ports or the local AS number. See [Control API](#control-api) to interact with the running daemon.

### Configuration

Set these optional environment variables before you run `blood run`:

| Variable | Default | Description |
|---|---|---|
| `BLOODYBGP_AS` | `65001` | Local AS number |
| `BLOODYBGP_ROUTER_ID` | `1.1.1.1` | BGP Identifier (IPv4) |
| `BLOODYBGP_PORT` | `1790` | BGP-4 TCP listen port |
| `BLOODYBGP_HTTP_PORT` | `8080` | HTTP control API port |

## Examples

### Encode and decode a BGP-4 UPDATE

`encode_message` and `decode_message` work on byte buffers without sockets. See [`packet_tests.blood`](packet_tests.blood) for all codec tests.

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

`exchange_wire_messages` encodes each message to RFC 4271 bytes and decodes it on the peer. See [`api_tests.blood`](api_tests.blood) for the full test.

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

`provide` supplies a fixed clock and mounts `ApiApp` for `http.call` without a network socket. See [`api_tests.blood`](api_tests.blood) for all endpoint checks.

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

Start the daemon (see [Get started](#get-started)), then call these endpoints on `http://127.0.0.1:8080`. Invalid input returns `400`, duplicate peers return `409`, missing items return `404`, and malformed JSON returns `422`.

| Method | Path | Description |
|---|---|---|
| `GET` | `/` | Returns API metadata and endpoint list |
| `GET` | `/global` | Returns local AS, router ID, peer counts, and RIB counts |
| `GET` | `/peers` | Lists configured peers and their FSM state |
| `POST` | `/peers` | Adds a peer (`201`) |
| `DELETE` | `/peers/{ip}` | Removes a peer and withdraws its routes (`204`) |
| `GET` | `/rib` | Lists Loc-RIB best paths |
| `POST` | `/rib` | Injects a local IPv4 route (`201`) |
| `DELETE` | `/rib` | Withdraws a local IPv4 route (`204`) |

```sh
curl http://127.0.0.1:8080/global
curl -X POST http://127.0.0.1:8080/peers -H "Content-Type: application/json" \
  -d '{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}'
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24","next_hop":"192.0.2.1","communities":["65001:100"]}'
curl http://127.0.0.1:8080/rib
```

## Benchmarks

### Test environment

- **Machine:** Apple M1 (`arm64`), macOS
- **BloodyBGP:** `blood 0.0.21 --release` ([`packet.blood`](packet.blood) + [`table.blood`](table.blood))
- **RustyBGP:** [`osrg/rustybgp`](https://github.com/osrg/rustybgp) on `rustc 1.100.1 --release`, `lto = true` (`rustybgp-packet` + `rustybgp-table`)
- **Method:** Identical **91-byte** RFC 4271 `UPDATE` frames and **10,000 `/24` prefixes × 2 peers**. Median of 3 runs after warmup.

> [!NOTE]
> `rustybgp-kernel` requires Linux (`rtnetlink`). This macOS benchmark compares the cross-platform wire codec and RIB crates only.

### Throughput and latency

| Workload | Operations | BloodyBGP | RustyBGP | Per-op (Blood / Rust) | Faster |
|---|---:|---:|---:|---:|---|
| **UPDATE decode** (91 B) | 500,000 | **70.40 ms** (7.10M/s) | 177.68 ms (2.81M/s) | **140.8 ns** / 355.4 ns | **BloodyBGP (2.52×)** |
| **UPDATE encode** (91 B) | 500,000 | 75.34 ms (6.64M/s) | **65.57 ms** (7.63M/s) | 150.6 ns / **131.1 ns** | **RustyBGP (1.15×)** |
| **RIB insert** (10k × 2 peers) | 20,000 | 6.92 ms (2.89M/s) | **2.93 ms** (6.82M/s) | 346.1 ns / **146.6 ns** | **RustyBGP (2.36×)** |
| **RIB withdraw** (2 peers) | 20,000 | 2.14 ms (9.36M/s) | **1.13 ms** (17.68M/s) | 106.8 ns / **56.6 ns** | **RustyBGP (1.89×)** |

### Binary size and memory

| Metric | BloodyBGP | RustyBGP | Lower |
|---|---:|---:|---|
| **Release binary size** | **230 KB** | 631 KB | **BloodyBGP (2.74×)** |
| **Peak RSS** (`/usr/bin/time -l`) | **10.99 MB** | 21.74 MB | **BloodyBGP (1.98×)** |

### Why the results differ

- **Decode speed.** `bloodybgp` runs a single-pass parser over `std.bytes.Reader`. `rustybgp` allocates an `FnvHashSet` per `UPDATE` for RFC 7606 duplicate-attribute checks, sorts and deduplicates `PathAttributes`, and wraps attributes in `Arc`.
- **RIB speed.** `bloodybgp` uses `Map<str, Vec<Path>>` and clones `Path` structs on insert and sort. `rustybgp-table` uses typed prefix keys, shared `Arc<PathAttributes>`, and an `IdAllocator`.
- **Overflow checks.** Blood keeps checked integer overflow on in `--release` builds. Even with these checks, sequential `UPDATE` encoding stays within `1.15×` of Rust.

## Repository

### Source files

| File | Purpose |
|---|---|
| [`package.blood`](package.blood) | Declares the package entry point and capability grants |
| [`packet.blood`](packet.blood) | Implements the RFC 4271 wire codec, IPv4/CIDR helpers, and 4-byte ASN support |
| [`table.blood`](table.blood) | Implements Adj-RIB-In, Loc-RIB, 7-step best-path selection, and split-horizon |
| [`fsm.blood`](fsm.blood) | Implements the RFC 4271 peer Finite State Machine |
| [`daemon.blood`](daemon.blood) | Manages shared state, the TCP speaker loop, and the in-memory wire pump |
| [`api.blood`](api.blood) | Serves the HTTP/JSON [Control API](#control-api) on `http.App` |
| [`main.blood`](main.blood) | Loads [Configuration](#configuration) and starts both servers |

### Test suites

| File | Coverage |
|---|---|
| [`packet_tests.blood`](packet_tests.blood) | Wire round-trips, stream framing, and decode errors |
| [`table_tests.blood`](table_tests.blood) | All 7 best-path tie-breakers, AS-loop filtering, and failover |
| [`fsm_tests.blood`](fsm_tests.blood) | State transitions, `OPEN` validation, and hold-timer errors |
| [`api_tests.blood`](api_tests.blood) | In-memory HTTP API checks and two-speaker wire convergence |

## Issues and license

Report bugs or suggest features in [issues](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

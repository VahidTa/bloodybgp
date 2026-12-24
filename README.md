<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 routing daemon written in Blood.**

[What it does](#what-it-does) · [Quick start](#quick-start) · [Examples](#examples) · [Control API](#control-api) · [Benchmarks](#benchmarks) · [Project layout](#project-layout)

</div>

> [!WARNING]
> **Early & experimental.** BloodyBGP is built on pre-alpha [Blood](https://github.com/anomalyco/blood) (`0.0.21`), which may still break between releases. It's a clean core BGP-4 daemon — not a production router yet (no route-policy engine or kernel FIB integration).

BloodyBGP is a compact, readable BGP-4 daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to a tiny native binary with no garbage collector and no `unsafe` code.

Watch the 12-second launch trailer rendered and audio-scored in pure Blood → WebAssembly: [`docs/assets/bloodybgp-demo.mp4`](docs/assets/bloodybgp-demo.mp4) (source in [`tools/wasm-video/`](tools/wasm-video/)).

## Contents

- [What it does](#what-it-does) — Core protocol, peering, and API features
- [Quick start](#quick-start) — Install Blood, run the tests, and start the daemon
  - [Configuration](#configuration) — Optional environment variables
- [Examples](#examples) — Wire codec, in-memory peering, and API tests
- [Control API](#control-api) — HTTP/JSON endpoints and `curl` examples
- [Benchmarks](#benchmarks) — Head-to-head results against RustyBGP on Apple M1
- [Project layout](#project-layout) — How `src/` is organized
- [Issues & license](#issues--license)

## What it does

- **BGP-4 & MP-BGP wire codec ([`src/packet/codec.blood`](src/packet/codec.blood))** — Encodes and decodes `OPEN`, `UPDATE`, `KEEPALIVE`, `NOTIFICATION`, and `ROUTE-REFRESH` (RFC 2918), including IPv4/IPv6 unicast (`MP_REACH_NLRI` / `MP_UNREACH_NLRI`, RFC 4760), extended-length attributes, 4-byte ASNs (RFC 6793), and zero-alloc RFC 7606 error handling (bitmask duplicate tracking, canonical flag checks, treat-as-withdraw, and attribute discard).
- **Clean peer state machine ([`src/fsm/peer.blood`](src/fsm/peer.blood))** — A pure event-driven RFC 4271 FSM (`Idle` → `Established`) with `OPEN` validation, capability negotiation (IPv6, Route Refresh, 4-byte ASN), hold-time negotiation, and `NOTIFICATION` generation.
- **Dual-stack `u64`-keyed RIB & Route Reflector ([`src/table/rib.blood`](src/table/rib.blood))** — Stores IPv4 Adj-RIB-In/Loc-RIB entries keyed by packed `u64` prefixes plus IPv6 unicast entries with in-place updates and removals. Runs RFC 4271 §9.1.2.2 + RFC 4456 best-path selection (`ORIGINATOR_ID`, `CLUSTER_LIST` loop prevention & tie-breaker), filters AS loops, prepends eBGP AS paths, rewrites eBGP next hops, and supports RR client reflection.
- **Route Policy Engine ([`src/table/policy.blood`](src/table/policy.blood))** — Evaluates pre-compiled IPv4/IPv6 import and export policy chains with `ge`/`le` prefix sets, structured AS-path matching, community lists (`any`/`all`/`invert`), neighbor/MED/local-pref/origin/family conditions, and in-place attribute rewrites (`local-pref`, `med` replace/add with clamping, AS-path prepend, community add/remove/replace, origin, next-hop). Updating a peer's policy automatically queues `ROUTE-REFRESH` or re-advertises the Loc-RIB.
- **Concurrent peering & real timers ([`src/daemon/server.blood`](src/daemon/server.blood))** — Runs 4 parallel non-blocking peer workers alongside an active dial scheduler with `ConnectRetry` backoff. Enforces live Keepalive and Hold timers and propagates route updates and withdrawals immediately.
- **HTTP/JSON control API ([`src/api/http.blood`](src/api/http.blood))** — Lets you inspect status, add or remove peers, and inject or withdraw local routes over HTTP using Blood's `http.App`.
- **Easy to test ([Examples](#examples))** — Codec, FSM, RIB, HTTP API, and two-speaker convergence tests run purely in memory without opening sockets, plus a live loopback TCP test in [`src/tests/peering_tests.blood`](src/tests/peering_tests.blood).
- **Explicit capability grants ([`package.blood`](package.blood))** — Blood gives dependencies zero host access by default; `package.blood` grants only what `http` and its transitive packages actually need.

## Quick start

First, install [Blood](https://github.com/anomalyco/blood) if you haven't already:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh &&
  sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
```

Then clone BloodyBGP, run the checks and tests, and launch the daemon:

```sh
git clone https://github.com/VahidTa/bloodybgp && cd bloodybgp
blood pkg lock
blood check
blood test
blood run
```

By default, it starts a BGP-4 TCP listener on `127.0.0.1:1790` and an HTTP control API on `http://127.0.0.1:8080`.

### Configuration

All settings are optional environment variables:

| Variable | Default | What it sets |
|---|---|---|
| `BLOODYBGP_AS` | `65001` | Local AS number |
| `BLOODYBGP_ROUTER_ID` | `1.1.1.1` | BGP Identifier (IPv4) |
| `BLOODYBGP_PORT` | `1790` | BGP-4 TCP listen port |
| `BLOODYBGP_HTTP_PORT` | `8080` | HTTP control API port |

## Examples

### Encode and decode a BGP-4 UPDATE

`encode_message` and `decode_message` work straight on byte buffers with no socket involved. More cases live in [`src/tests/packet_tests.blood`](src/tests/packet_tests.blood).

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

### Run a two-speaker BGP-4 session in memory

`exchange_wire_messages` encodes each message to RFC 4271 bytes and decodes it on the receiving speaker — useful for verifying full handshake and convergence without touching TCP. See [`src/tests/api_tests.blood`](src/tests/api_tests.blood).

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

### Test the HTTP control API without binding a port

`provide` swaps in a fixed clock and mounts `ApiApp` directly for `http.call`. See [`src/tests/api_tests.blood`](src/tests/api_tests.blood).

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

While `blood run` is running, the control API listens on `http://127.0.0.1:8080`. Invalid input returns `400`, duplicate peers return `409`, missing items return `404`, and malformed JSON returns `422`.

| Method | Endpoint | What it does |
|---|---|---|
| `GET` | `/` | Shows API metadata and available endpoints |
| `GET` | `/global` | Returns local AS, router ID, peer counts, and RIB counts |
| `GET` | `/peers` | Lists configured peers and their current FSM state |
| `POST` | `/peers` | Adds a new peer (`201`) |
| `DELETE` | `/peers/{ip}` | Removes a peer and withdraws its routes (`204`) |
| `POST` | `/peers/{ip}/refresh` | Queues IPv4/IPv6 `ROUTE-REFRESH` requests (`202`, `409` if not established) |
| `POST` | `/peers/{ip}/policy` | Assigns import/export policies and default action to a peer (`200`) |
| `GET` | `/rib` | Lists current IPv4 and IPv6 Loc-RIB best paths |
| `POST` | `/rib` | Injects a local IPv4 or IPv6 route (`201`) |
| `DELETE` | `/rib` | Withdraws a local IPv4 or IPv6 route (`204`) |
| `GET` | `/policies/prefix-sets` | Lists configured dual-stack prefix sets |
| `POST` | `/policies/prefix-sets` | Creates or replaces a dual-stack prefix set (`201`) |
| `DELETE` | `/policies/prefix-sets/{name}` | Deletes a prefix set (`204`) |
| `GET` | `/policies` | Lists configured route policies |
| `POST` | `/policies` | Creates or replaces a route policy (`201`) |
| `DELETE` | `/policies/{name}` | Deletes a route policy (`204`) |

```sh
# Check daemon status
curl http://127.0.0.1:8080/global

# Add a peer
curl -X POST http://127.0.0.1:8080/peers -H "Content-Type: application/json" \
  -d '{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}'

# Inject a local route and inspect the Loc-RIB
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24","next_hop":"192.0.2.1","communities":["65001:100"]}'
curl http://127.0.0.1:8080/rib

# Define a prefix set, policy, and attach it to a peer
curl -X POST http://127.0.0.1:8080/policies/prefix-sets -H "Content-Type: application/json" \
  -d '{"name":"deny-bogon","v4":[{"prefix":"10.0.0.0/12","min_len":24,"max_len":24}]}'
curl -X POST http://127.0.0.1:8080/policies -H "Content-Type: application/json" \
  -d '{"name":"edge-in","statements":[{"name":"drop","conditions":[{"kind":"prefix_set","prefix_set":"deny-bogon"}],"disposition":"reject"},{"name":"boost","conditions":[{"kind":"community","communities":["65002:100"]}],"actions":{"local_pref":250},"disposition":"accept"}]}'
curl -X POST http://127.0.0.1:8080/peers/10.0.0.2/policy -H "Content-Type: application/json" \
  -d '{"import_policies":["edge-in"],"default_import_accept":true}'
```

## Benchmarks

Compared on an **Apple M1 (`arm64`)** running `blood 0.0.21 --release` against [`osrg/rustybgp`](https://github.com/osrg/rustybgp) (`rustybgp-packet` + `rustybgp-table` on `rustc 1.100.1 --release` with `lto = true`).

All workloads run the median of 3 runs after warmup:
- **IPv4 `UPDATE`:** identical **91-byte** RFC 4271 frame (4 prefixes, 4-byte ASNs, MED, LOCAL_PREF, 2 communities).
- **IPv6 MP-BGP `UPDATE`:** identical `MP_REACH_NLRI` (`AFI=2, SAFI=1`, 4 prefixes `/32`–`/128`). BloodyBGP encodes **131 bytes** (1-byte length when `≤ 255`); RustyBGP always sets `FLAG_EXTENDED` for **132 bytes**.
- **RIB insert / withdraw:** **10,000 prefixes × 2 peers** (20,000 paths total; `/24` for IPv4, `/48` for IPv6).
- **Policy-filtered RIB insert:** **20,000 IPv4 paths** carrying community `65002:100` through a 2-statement import policy (reject `10.0.0.0/12 ge 24 le 24`, then match `10.0.0.0/8 ge 24 le 24` + community `65002:100` → set `local-pref 250`, add `65001:999`, `accept`). Both engines kept the exact same **5,904 destinations / 11,808 paths**.

> [!NOTE]
> `rustybgp-kernel` is Linux-only (`rtnetlink`), so this macOS benchmark compares the wire codec, RIB, and policy engine crates directly.

### IPv4 codec & RIB

| Workload | Ops | BloodyBGP | RustyBGP | Per-op (Blood / Rust) | Faster |
|---|---:|---:|---:|---:|---|
| **IPv4 UPDATE decode** (91 B) | 500,000 | **79.08 ms** (6.32M/s) | 179.48 ms (2.79M/s) | **158.1 ns** / 359.0 ns | **BloodyBGP (2.27×)** |
| **IPv4 UPDATE encode** (91 B) | 500,000 | **32.97 ms** (15.17M/s) | 65.96 ms (7.58M/s) | **65.9 ns** / 131.9 ns | **BloodyBGP (2.00×)** |
| **IPv4 RIB insert** (10k × 2 peers) | 20,000 | **1.72 ms** (11.65M/s) | 3.15 ms (6.35M/s) | **85.8 ns** / 157.4 ns | **BloodyBGP (1.83×)** |
| **IPv4 RIB withdraw** (2 full peers) | 20,000 | 1.65 ms (12.11M/s) | **1.28 ms** (15.68M/s) | 82.5 ns / **63.8 ns** | **RustyBGP (1.29×)** |

### IPv6 MP-BGP codec & RIB

| Workload | Ops | BloodyBGP | RustyBGP | Per-op (Blood / Rust) | Faster |
|---|---:|---:|---:|---:|---|
| **IPv6 UPDATE decode** (131 / 132 B) | 500,000 | **102.15 ms** (4.89M/s) | 251.31 ms (1.99M/s) | **204.2 ns** / 502.6 ns | **BloodyBGP (2.46×)** |
| **IPv6 UPDATE encode** (131 / 132 B) | 500,000 | **37.02 ms** (13.51M/s) | 75.28 ms (6.64M/s) | **74.0 ns** / 150.6 ns | **BloodyBGP (2.03×)** |
| **IPv6 RIB insert** (10k × 2 peers) | 20,000 | **1.92 ms** (10.43M/s) | 3.38 ms (5.92M/s) | **95.9 ns** / 168.9 ns | **BloodyBGP (1.76×)** |
| **IPv6 RIB withdraw** (2 full peers) | 20,000 | 2.12 ms (9.43M/s) | **1.20 ms** (16.61M/s) | 106.0 ns / **60.2 ns** | **RustyBGP (1.76×)** |

### Policy-filtered RIB insert

| Workload | Ops | BloodyBGP | RustyBGP | Per-op (Blood / Rust) | Faster |
|---|---:|---:|---:|---:|---|
| **Policy RIB insert** (11,808 kept) | 20,000 | **2.46 ms** (8.13M/s) | 5.54 ms (3.61M/s) | **123.0 ns** / 277.1 ns | **BloodyBGP (2.25×)** |

### Binary size & memory

| Metric | BloodyBGP | RustyBGP | Lower |
|---|---:|---:|---|
| **Release binary size** | **261 KB** | 2.07 MB | **BloodyBGP (8.12×)** |
| **Peak RSS** (`/usr/bin/time -l`) | **22.39 MB** | 26.83 MB | **BloodyBGP (1.20×)** |

### What's behind the numbers

- **Why decode is 2.27–2.46× faster:** BloodyBGP tracks duplicate attributes with a **zero-alloc `u64` bitmask** (codes `< 64`) and canonical flag checks. RustyBGP allocates an `FnvHashSet`, sorts/deduplicates `PathAttributes`, and wraps them in `Arc`.
- **Why encode is 2.00–2.03× faster:** BloodyBGP writes attribute headers and payloads **directly into the output buffer** with zero temporary `Bytes` allocations (2.35–2.60× faster than the earlier buffered encoder), and writes the 16-byte marker as two `u64` stores.
- **Why policy RIB insert is 2.25× faster (and 8.12× smaller binary):** BloodyBGP pre-compiles policies into flat integer/bitmask conditions and mutates `Path` fields directly with zero regex dependencies. RustyBGP links the `regex` crate (lifting its benchmark binary from `631 KB` to `2.07 MB`) and formats/matches communities with regexes alongside `IpLookupTable` prefix lookups.
- **Why RustyBGP still wins full-table peer-drop withdraw:** BloodyBGP's per-peer reverse index (`peer_v4` / `peer_v6`) makes dropping a small peer in a large RIB **O(peer's routes)** instead of scanning every prefix bucket. In this benchmark where both peers hold 100% of the table, the extra per-key map lookups make full-table drops slightly slower than RustyBGP's direct removal.

## Project layout

```text
bloodybgp/
├── package.blood              # Manifest, entry point, and capability grants
├── package.lock               # Locked dependency versions
├── docs/assets/
│   ├── bloodybgp.svg          # Logo
│   └── bloodybgp-demo.mp4     # Launch trailer (rendered in Blood WASM)
├── tools/wasm-video/          # Blood → WebAssembly video + audio renderer
└── src/
    ├── main.blood             # Entrypoint and env config
    ├── packet/codec.blood     # RFC 4271 wire codec, CIDR & 4-byte ASN helpers
    ├── table/
    │   ├── rib.blood          # Dual-stack Adj-RIB-In / Loc-RIB & best-path selection
    │   └── policy.blood       # Route Policy Engine & pre-compiled chains
    ├── fsm/peer.blood         # Peer Finite State Machine
    ├── daemon/server.blood    # Shared state, concurrent TCP peering & timers
    ├── api/http.blood         # HTTP/JSON control API
    └── tests/
        ├── packet_tests.blood
        ├── table_tests.blood
        ├── fsm_tests.blood
        ├── api_tests.blood
        ├── peering_tests.blood
        ├── rfc_extensions_tests.blood
        └── policy_tests.blood
```

## Issues & license

Found a bug or have an idea? Open an [issue](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

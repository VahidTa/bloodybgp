<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 routing daemon written in Blood.**

[What it does](#what-it-does) · [Quick start](#quick-start) · [Examples](#examples) · [Control API](#control-api) · [`bldctl` CLI](#bldctl-cli) · [Benchmarks](#benchmarks) · [Project layout](#project-layout)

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
- [`bldctl` CLI](#bldctl-cli) — GoBGP-style command-line client
- [Benchmarks](#benchmarks) — Head-to-head results against RustyBGP and GoBGP on Apple M1
- [Project layout](#project-layout) — How `src/` is organized
- [Issues & license](#issues--license)

## What it does

- **BGP-4 & MP-BGP wire codec ([`src/packet/codec.blood`](src/packet/codec.blood))** — Encodes and decodes `OPEN`, `UPDATE`, `KEEPALIVE`, `NOTIFICATION`, and `ROUTE-REFRESH` (RFC 2918), including IPv4/IPv6 unicast (`MP_REACH_NLRI` / `MP_UNREACH_NLRI`, RFC 4760), extended-length attributes, 4-byte ASNs (RFC 6793), and zero-alloc RFC 7606 error handling (bitmask duplicate tracking, canonical flag checks, treat-as-withdraw, and attribute discard).
- **Clean peer state machine ([`src/fsm/peer.blood`](src/fsm/peer.blood))** — A pure event-driven RFC 4271 FSM (`Idle` → `Established`) with `OPEN` validation, capability negotiation (IPv6, Route Refresh, 4-byte ASN, Graceful Restart RFC 4724, ADD-PATH RFC 7911), hold-time negotiation, per-peer max-prefix Cease protection, and `NOTIFICATION` generation.
- **Dual-stack `u64`-keyed RIB & Route Reflector ([`src/table/rib.blood`](src/table/rib.blood))** — Stores IPv4 Adj-RIB-In/Loc-RIB entries keyed by packed `u64` prefixes plus IPv6 unicast entries with in-place updates, adaptive withdrawal (reverse index for sparse drops, sequential scan + `clear()`/`retain()` for bulk drops), Graceful Restart stale retention/EOR sweeping, and ADD-PATH multi-path selection. Runs RFC 4271 §9.1.2.2 + RFC 4456 best-path selection (`ORIGINATOR_ID`, `CLUSTER_LIST` loop prevention & tie-breaker), filters AS loops, prepends eBGP AS paths, rewrites eBGP next hops, and supports RR client reflection.
- **Route Policy Engine ([`src/table/policy.blood`](src/table/policy.blood))** — Evaluates pre-compiled IPv4/IPv6 import and export policy chains with `ge`/`le` prefix sets, structured AS-path matching, standard/extended (RFC 4360)/large (RFC 8092) community lists (`any`/`all`/`invert`), neighbor/MED/local-pref/origin/family conditions, and in-place attribute rewrites (`local-pref`, `med` replace/add with clamping, AS-path prepend, community add/remove/replace, origin, next-hop). Updating a peer's policy automatically queues `ROUTE-REFRESH` or re-advertises the Loc-RIB.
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
| `GET` | `/health` | Returns daemon liveness status, AS, router ID, and established peer count |
| `GET` | `/global` | Returns local AS, router ID, peer counts, and RIB counts |
| `GET` | `/peers` | Lists configured peers and their current FSM state |
| `GET` | `/peers/{ip}` | Returns detailed state, capabilities, and flags for one peer |
| `POST` | `/peers` | Adds a new peer (`201`) |
| `DELETE` | `/peers/{ip}` | Removes a peer and withdraws its routes (`204`) |
| `POST` | `/peers/{ip}/refresh` | Queues IPv4/IPv6 `ROUTE-REFRESH` requests (`202`, `409` if not established) |
| `POST` | `/peers/{ip}/reset` | Administratively resets a peer (`NOTIFICATION` Cease/4) and withdraws its routes (`202`) |
| `POST` | `/peers/{ip}/disable` | Administratively shuts down a peer (`NOTIFICATION` Cease/2, `admin_down=true`) (`200`) |
| `POST` | `/peers/{ip}/enable` | Re-enables an administratively disabled peer for dialing (`200`) |
| `GET` | `/peers/{ip}/adj-in` | Lists routes learned from `{ip}` (optional `?family=ipv4\|ipv6`) |
| `GET` | `/peers/{ip}/adj-out` | Lists post-export-policy routes advertised to `{ip}` (optional `?family=ipv4\|ipv6`) |
| `POST` | `/peers/{ip}/policy` | Assigns import/export policies and default action to a peer (`200`) |
| `GET` | `/rib` | Lists current IPv4/IPv6 Loc-RIB best paths (optional `?family=ipv4\|ipv6&prefix=<cidr>`) |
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

## `bldctl` CLI

`bldctl` is a standalone pure-Blood CLI modeled after `gobgp` for operating a running `bloodybgp` daemon over its HTTP/JSON control API. Build both binaries from the workspace root:

```sh
blood build --release bloodybgp.main -o bloodybgp
blood build --release bldctl.main -o bldctl
```

By default `bldctl` connects to `BLDCTL_ADDR` or `http://127.0.0.1:8080`. Pass `-u`/`--host ADDR` to override the daemon address and `-j`/`--json` for raw JSON output.

```sh
# Health and global summary
./bldctl health
./bldctl global
./bldctl -u 127.0.0.1:8080 global -j

# Manage neighbors
./bldctl neighbor add 10.0.0.2 as 65002 --rr-client --gr --max-prefix 100 --desc edge
./bldctl neighbor
./bldctl neighbor 10.0.0.2
./bldctl neighbor 10.0.0.2 disable
./bldctl neighbor 10.0.0.2 enable
./bldctl neighbor 10.0.0.2 reset
./bldctl neighbor 10.0.0.2 softreset

# Inspect and manipulate dual-stack RIB & per-peer tables
./bldctl global rib add 203.0.113.0/24 nexthop 192.0.2.1 --community 65001:100
./bldctl global rib add 2001:db8:1::/48 nexthop 2001:db8::1
./bldctl global rib
./bldctl global rib -a ipv6
./bldctl neighbor 10.0.0.2 adj-out
./bldctl neighbor 10.0.0.2 adj-in
./bldctl global rib del 203.0.113.0/24

# Configure policies and attach to a peer
./bldctl policy prefix add block 10.0.0.0/12 24..24
./bldctl policy add edge-in --stmt drop --prefix-set block --action reject
./bldctl policy assign 10.0.0.2 --import edge-in
./bldctl policy
./bldctl neighbor del 10.0.0.2
```

## Benchmarks

Compared on an **Apple M1 (`arm64`)** across three implementations:
- **BloodyBGP** — `blood 0.0.21 --release`
- **[`osrg/rustybgp`](https://github.com/osrg/rustybgp)** — `rustybgp-packet` + `rustybgp-table` on `rustc 1.100.1 --release` with `lto = true`
- **[`osrg/gobgp`](https://github.com/osrg/gobgp) (`v3.12.0`)** — `pkg/packet/bgp` + `internal/pkg/table` on `go 1.18 darwin/arm64` with `-ldflags="-s -w"`

All workloads run the median of 3 runs after warmup:
- **IPv4 `UPDATE`:** identical **91-byte** RFC 4271 frame (4 prefixes, 4-byte ASNs, MED, LOCAL_PREF, 2 communities).
- **IPv6 MP-BGP `UPDATE`:** identical `MP_REACH_NLRI` (`AFI=2, SAFI=1`, 4 prefixes `/32`–`/128`). BloodyBGP and GoBGP encode **131 bytes** (1-byte length when `≤ 255`); RustyBGP always sets `FLAG_EXTENDED` for **132 bytes**.
- **RIB insert / withdraw:** **10,000 prefixes × 2 peers** (20,000 paths total; `/24` for IPv4, `/48` for IPv6).
- **Policy-filtered RIB insert:** **20,000 IPv4 paths** carrying community `65002:100` through a 2-statement import policy (reject `10.0.0.0/12 ge 24 le 24`, then match `10.0.0.0/8 ge 24 le 24` + community `65002:100` → set `local-pref 250`, add `65001:999`, `accept`). All three engines kept the exact same **5,904 destinations / 11,808 paths**.

> [!NOTE]
> `rustybgp-kernel` is Linux-only (`rtnetlink`), so this macOS benchmark compares the wire codec, RIB, and policy engine packages directly.

### IPv4 codec & RIB

| Workload | Ops | BloodyBGP | RustyBGP | GoBGP | vs Rusty / vs Go |
|---|---:|---:|---:|---:|---|
| **IPv4 UPDATE decode** (91 B) | 500,000 | **88.30 ms** (177 ns) | 178.96 ms (358 ns) | 530.01 ms (1,060 ns) | **2.03×** / **6.00×** faster |
| **IPv4 UPDATE encode** (91 B) | 500,000 | **32.37 ms** (65 ns) | 66.64 ms (133 ns) | 365.56 ms (731 ns) | **2.06×** / **11.29×** faster |
| **IPv4 RIB insert** (10k × 2) | 20,000 | **1.82 ms** (91 ns) | 3.14 ms (157 ns) | 12.83 ms (641 ns) | **1.72×** / **7.04×** faster |
| **IPv4 RIB withdraw** (2 full peers) | 20,000 | 1.52 ms (76 ns) | **1.35 ms** (67 ns) | 19.49 ms (975 ns) | Rusty **1.13×** / **12.80×** vs Go |

### IPv6 MP-BGP codec & RIB

| Workload | Ops | BloodyBGP | RustyBGP | GoBGP | vs Rusty / vs Go |
|---|---:|---:|---:|---:|---|
| **IPv6 UPDATE decode** (131 / 132 B) | 500,000 | **110.56 ms** (221 ns) | 246.52 ms (493 ns) | 644.18 ms (1,288 ns) | **2.23×** / **5.83×** faster |
| **IPv6 UPDATE encode** (131 / 132 B) | 500,000 | **40.43 ms** (81 ns) | 74.79 ms (150 ns) | 413.00 ms (826 ns) | **1.85×** / **10.22×** faster |
| **IPv6 RIB insert** (10k × 2) | 20,000 | **2.20 ms** (110 ns) | 3.36 ms (168 ns) | 14.53 ms (726 ns) | **1.53×** / **6.60×** faster |
| **IPv6 RIB withdraw** (2 full peers) | 20,000 | 1.61 ms (81 ns) | **1.18 ms** (59 ns) | 21.78 ms (1,089 ns) | Rusty **1.37×** / **13.51×** vs Go |

### Policy-filtered RIB insert

| Workload | Ops | BloodyBGP | RustyBGP | GoBGP | vs Rusty / vs Go |
|---|---:|---:|---:|---:|---|
| **Policy RIB insert** (11,808 kept) | 20,000 | **2.40 ms** (120 ns) | 5.50 ms (275 ns) | 16.86 ms (843 ns) | **2.29×** / **7.02×** faster |

### Binary size & memory

| Metric | BloodyBGP | RustyBGP | GoBGP | vs Rusty / vs Go |
|---|---:|---:|---:|---|
| **Release binary size** | **294 KB** | 2.07 MB | 12.74 MB | **7.22×** / **44.44×** smaller |
| **Peak RSS** (`/usr/bin/time -l`) | 29.47 MB | **27.20 MB** | 34.28 MB | Rusty **1.08×** / **1.16×** vs Go |

### What's behind the numbers

- **Why decode is 2.03–2.23× faster than RustyBGP (5.83–6.00× vs GoBGP):** BloodyBGP tracks duplicate attributes with a **zero-alloc `u64` bitmask** (codes `< 64`) and canonical flag checks. RustyBGP allocates an `FnvHashSet`, sorts/deduplicates `PathAttributes`, and wraps them in `Arc`.
- **Why encode is 1.85–2.06× faster than RustyBGP (10.22–11.29× vs GoBGP):** BloodyBGP writes attribute headers and payloads **directly into the output buffer** with zero temporary `Bytes` allocations, and writes the 16-byte marker as two `u64` stores.
- **Why policy RIB insert is 2.29× faster than RustyBGP (7.02× vs GoBGP):** BloodyBGP pre-compiles policies into flat integer/bitmask conditions and mutates `Path` fields directly with zero regex dependencies. RustyBGP links the `regex` crate (lifting its benchmark binary from `631 KB` to `2.07 MB`) and formats/matches communities with regexes alongside `IpLookupTable` prefix lookups.
- **Adaptive withdraw & Milestone 4 memory tradeoff:** Switching `withdraw_peer` / `withdraw_v6_peer` to a sequential bucket scan + `clear()`/`retain()` for bulk drops cut IPv6 full-table withdraw by **24%** (`2.12 ms → 1.61 ms`) and IPv4 by **8%** (`1.65 ms → 1.52 ms`), while keeping the reverse index (**O(peer's routes)**) for sparse drops. Adding inline `Vec` headers for Extended/Large Communities and ADD-PATH path IDs on `Path` and `UpdateMessage` nudged Peak RSS from `22.39 MB` to `29.47 MB` (now `8%` above RustyBGP's `27.20 MB`), a clear target for attribute interning later.
- **Why GoBGP trails on microbenchmarks:** GoBGP allocates per-attribute/per-path interfaces and slices on the heap (triggering GC cycles — `18k` signals / `54k` involuntary context switches during the run) and carries the full Go runtime baseline (`12.74 MB` stripped binary), while also supporting a much broader set of BGP address families and production daemon features out of the box.

## Project layout

```text
bloodybgp/
├── workspace.blood            # Workspace members and capability grants
├── package.blood              # Daemon manifest and entry point
├── package.lock               # Locked dependency versions
├── docs/assets/
│   ├── bloodybgp.svg          # Logo
│   └── bloodybgp-demo.mp4     # Launch trailer (rendered in Blood WASM)
├── tools/
│   ├── bldctl/                # Standalone `bldctl` CLI entrypoint package
│   │   ├── package.blood
│   │   └── src/main.blood
│   └── wasm-video/            # Blood → WebAssembly video + audio renderer
└── src/
    ├── main.blood             # Daemon entrypoint and env config
    ├── cli/bldctl.blood       # GoBGP-style CLI implementation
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
        ├── policy_tests.blood
        ├── milestone4_tests.blood
        └── bldctl_tests.blood
```

## Issues & license

Found a bug or have an idea? Open an [issue](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

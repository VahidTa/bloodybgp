<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 routing daemon written in Blood.**

[What it does](#what-it-does) · [Quick start](#quick-start) · [Examples](#examples) · [Control API](#control-api) · [`bldctl` CLI](#bldctl-cli) · [Benchmarks](#benchmarks) · [Known limitations](#known-limitations) · [Project layout](#project-layout)

</div>

> [!WARNING]
> **Early & experimental.** BloodyBGP is built on pre-alpha [Blood](https://github.com/anomalyco/blood) (`0.0.22`), which may still break between releases. It includes a full routing core (codec, FSM, dual-stack RIB, per-peer Adj-RIB-Out, policy engine, RPKI/RTR, BMP, Prometheus metrics, declarative config reload, and `bldctl`), but no kernel FIB integration yet.

BloodyBGP is a compact, readable BGP-4 daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to a tiny native binary with no garbage collector and no `unsafe` code.

<div align="center">
  <a href="docs/assets/bloodybgp-demo.mp4">
    <img src="docs/assets/bloodybgp-demo.gif" alt="BloodyBGP launch trailer (click for full 720p MP4 with audio)" width="560">
  </a>
  <br>
  <sub>12-second launch trailer rendered and audio-scored in pure Blood → WebAssembly — <a href="docs/assets/bloodybgp-demo.mp4">watch full 720p MP4 with audio</a> · <a href="tools/wasm-video/">source</a></sub>
</div>

## Contents

- [What it does](#what-it-does) — Core protocol, peering, and API features
- [Quick start](#quick-start) — Install Blood, run the tests, and start the daemon
  - [Configuration](#configuration) — Optional environment variables
- [Examples](#examples) — Wire codec, in-memory peering, and API tests
- [Control API](#control-api) — HTTP/JSON endpoints and `curl` examples
- [`bldctl` CLI](#bldctl-cli) — GoBGP-style command-line client
- [Benchmarks](#benchmarks) — Head-to-head results against RustyBGP and GoBGP on Apple M1
- [Known limitations](#known-limitations) — What does not work yet
- [Project layout](#project-layout) — How `src/` is organized
- [Issues & license](#issues--license)

## What it does

- **BGP-4 & MP-BGP wire codec ([`src/packet/codec.blood`](src/packet/codec.blood))** — Encodes and decodes `OPEN`, `UPDATE`, `KEEPALIVE`, `NOTIFICATION`, and `ROUTE-REFRESH` (RFC 2918), including IPv4/IPv6 unicast (`MP_REACH_NLRI` / `MP_UNREACH_NLRI`, RFC 4760), extended-length attributes, 4-byte ASNs (RFC 6793), and zero-alloc RFC 7606 error handling (bitmask duplicate tracking, canonical flag checks, treat-as-withdraw, and attribute discard).
- **Clean peer state machine ([`src/fsm/peer.blood`](src/fsm/peer.blood))** — A pure event-driven RFC 4271 FSM (`Idle` → `Established`) with `OPEN` validation, capability negotiation (IPv6, Route Refresh, 4-byte ASN, Graceful Restart RFC 4724, ADD-PATH RFC 7911), hold-time negotiation, per-peer max-prefix Cease protection, and `NOTIFICATION` generation.
- **Dual-stack `u64`-keyed RIB, Adj-RIB-Out & Route Reflector ([`src/table/rib.blood`](src/table/rib.blood), [`src/daemon/server.blood`](src/daemon/server.blood))** — Stores IPv4 Adj-RIB-In/Loc-RIB entries keyed by packed `u64` prefixes plus IPv6 unicast entries with in-place updates, adaptive withdrawal (reverse index for sparse drops, sequential scan + `clear()`/`retain()` for bulk drops), Graceful Restart stale retention/EOR sweeping, and ADD-PATH multi-path selection. Full-delta withdrawals (`withdraw_peer_delta` / `sweep_stale_peer_delta`) promote and announce backup paths on peer drop or GR expiration, while per-peer **Adj-RIB-Out** tracking sends explicit withdrawals whenever a best-path change is suppressed by export policy, split horizon, or live policy reload. Runs RFC 4271 §9.1.2.2 + RFC 4456 best-path selection (`ORIGINATOR_ID`, `CLUSTER_LIST` loop prevention & tie-breaker), filters AS loops, prepends eBGP AS paths, rewrites IPv4 eBGP next hops, honors the well-known `NO_EXPORT` / `NO_ADVERTISE` communities, and supports RR client reflection.
- **Route Policy Engine ([`src/table/policy.blood`](src/table/policy.blood))** — Evaluates pre-compiled IPv4/IPv6 import and export policy chains with `ge`/`le` prefix sets, structured AS-path matching, standard/extended (RFC 4360)/large (RFC 8092) community lists (`any`/`all`/`invert`), **RPKI origin validation state** (`valid`/`invalid`/`not-found`), neighbor/MED/local-pref/origin/family conditions, and in-place attribute rewrites (`local-pref`, `med` replace/add with clamping, AS-path prepend, community add/remove/replace, origin, next-hop). Changing a peer's assignment, a policy body, or a prefix set automatically queues `ROUTE-REFRESH` or re-advertises the Loc-RIB, and a policy that cannot be resolved rejects routes instead of letting them through.
- **RPKI / RTR Origin Validation ([`src/rpki/roa.blood`](src/rpki/roa.blood), [`src/rpki/rtr.blood`](src/rpki/rtr.blood))** — Sorted dual-stack VRP table implementing RFC 6811 origin validation (`Valid`/`Invalid`/`NotFound`) with source isolation (`static` vs `rtr`), plus an RFC 8210 RTR v1/v0 PDU codec and background sync worker that automatically revalidates the RIB when VRPs change or expire, requesting `ROUTE-REFRESH` from peers whose import policy uses RPKI state.
- **Declarative Config & Live Reload ([`src/config/config.blood`](src/config/config.blood))** — Loads JSON configs at startup (`--config` / `BLOODYBGP_CONFIG`, see [`examples/bloodybgp.json`](examples/bloodybgp.json)) and applies atomic live reloads via `POST /config/reload` — reconciling policies, peers, static ROAs, RTR caches, and BMP collectors without dropping unchanged `Established` sessions. Changing `remote_as` resets the session; hold-time, Graceful Restart, and ADD-PATH changes apply from the next session.
- **Observability: BMP & Prometheus ([`src/bmp/bmp.blood`](src/bmp/bmp.blood), [`src/metrics/prometheus.blood`](src/metrics/prometheus.blood))** — Streams RFC 7854 BMP v3 frames (`Initiation`, `PeerUp`, `PeerDown`, `RouteMonitoring`, `Termination`) to a TCP collector and exposes Prometheus 0.0.4 metrics on `GET /metrics`.
- **Event-driven `std.sys.Poll` BGP reactor ([`src/daemon/server.blood`](src/daemon/server.blood))** — Runs a single non-blocking `Poll` reactor with no fixed peer limit, **dual-stack IPv4 & IPv6 TCP neighbor peering** (with `AF_INET6` `getpeername` and IPv4-mapped IPv6 unwrapping), buffered `send_from` TX queues with per-peer overflow caps (`max_tx_bytes` + `bloodybgp_peer_tx_overflow_drops_total`), strict remote-IP peer matching (unconfigured incoming peers rejected), **RFC 4271 §6.8 connection collision resolution**, configurable bind address (`BLOODYBGP_LISTEN` / `listen_addr`), **graceful `SIGINT`/`SIGTERM` shutdown** (`NOTIFICATION` Cease/2 + BMP `Termination`), live Keepalive/Hold timers, and background RPKI/RTR and BMP workers.
- **Verified GoBGP wire interop** — Tested live over loopback against **GoBGP `v3.12.0`** covering 4-byte ASN, IPv6 MP-BGP, Route Refresh, and Graceful Restart capability negotiation, bidirectional IPv4/IPv6 routes with MED and communities, withdrawals, simultaneous dialing from both sides, administrative resets, live policy reload, and clean `SIGTERM` shutdown.
- **HTTP/JSON control API & `bldctl` CLI ([`src/api/http.blood`](src/api/http.blood), [`src/cli/bldctl.blood`](src/cli/bldctl.blood))** — GoBGP-style REST endpoints and a standalone pure-Blood CLI covering IPv4/IPv6 neighbors, dual-stack RIB/`adj-in`/`adj-out`, policies, RPKI/RTR, BMP, Prometheus metrics, and config reload.
- **Easy to test ([Examples](#examples))** — 79 tests covering wire codec, FSM, RIB, failover announcements, Adj-RIB-Out stale withdrawals, partial non-blocking `send_from`, TX overflow cap, RFC 4271 collision detection, strict IP peer auth, IPv6 TCP peering, graceful shutdown, session identity across reconnects, policies, RFC extensions, HTTP API, `bldctl`, RPKI/RTR, BMP, metrics, config reload, and live loopback TCP peering/large-table/RTR/BMP sessions.
- **Explicit capability grants ([`workspace.blood`](workspace.blood))** — Blood gives dependencies zero host access by default; `workspace.blood` grants only what `http` and its transitive packages actually need.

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

Start with a declarative JSON config file via `--config <path>` / `-c <path>` (see [`examples/bloodybgp.json`](examples/bloodybgp.json)) or `BLOODYBGP_CONFIG`. Environment variables override the config file's `global` section:

| Variable / Flag | Default | What it sets |
|---|---|---|
| `--config` / `BLOODYBGP_CONFIG` | *(none)* | Path to declarative JSON config file |
| `BLOODYBGP_AS` | `65001` | Local AS number |
| `BLOODYBGP_ROUTER_ID` | `1.1.1.1` | BGP Identifier (IPv4) |
| `BLOODYBGP_LISTEN` | `127.0.0.1` | IPv4/IPv6 bind address for BGP & HTTP listeners (e.g. `0.0.0.0`, `::1`, `::`) |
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
| `GET` | `/metrics` | Exposes Prometheus 0.0.4 text metrics (peers, RIB, RPKI/RTR, BMP, reloads) |
| `GET` | `/config` | Exports live daemon state as a declarative JSON config |
| `POST` | `/config/reload` | Atomically validates and reloads config (inline JSON body or configured file) |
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
| `GET` | `/rpki/roas` | Lists loaded ROAs/VRPs (optional `?family=ipv4\|ipv6`) |
| `POST` | `/rpki/roas` | Adds a static ROA/VRP and revalidates the RIB (`201`) |
| `DELETE` | `/rpki/roas` | Removes a static ROA/VRP and revalidates the RIB (`204`) |
| `GET` | `/rpki/rtr` | Lists configured RPKI/RTR cache servers and sync status |
| `POST` | `/rpki/rtr` | Adds an RPKI/RTR (RFC 8210) cache server (`201`) |
| `DELETE` | `/rpki/rtr/{addr}` | Removes an RPKI/RTR cache server (`204`) |
| `GET` | `/rpki/validate` | Validates `?prefix=<cidr>&asn=<u32>` against the ROA table |
| `GET` | `/bmp` | Lists configured BMP (RFC 7854) collectors and counters |
| `POST` | `/bmp` | Adds a BMP collector (`201`) |
| `DELETE` | `/bmp/{addr}` | Removes a BMP collector (`204`) |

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

# Configure policies and attach to a peer (including RPKI condition)
./bldctl policy prefix add block 10.0.0.0/12 24..24
./bldctl policy add edge-in --stmt drop --prefix-set block --action reject
./bldctl policy add rpki-in --stmt drop-inv --rpki invalid --action reject
./bldctl policy assign 10.0.0.2 --import edge-in
./bldctl policy
./bldctl neighbor del 10.0.0.2

# RPKI / RTR, BMP, Prometheus metrics, and declarative config reload
./bldctl rpki roa add 203.0.113.0/24 65001 --max-len 24
./bldctl rpki validate 203.0.113.0/24 65001
./bldctl rpki rtr add 127.0.0.1 --port 3323
./bldctl bmp add 127.0.0.1 --port 11019
./bldctl metrics
./bldctl config show
./bldctl config reload examples/bloodybgp.json
```

## Benchmarks

Measured in December 2026 on an **Apple M1 (`arm64`)** across three implementations:
- **BloodyBGP** — `blood 0.0.22 --release`
- **[`osrg/rustybgp`](https://github.com/osrg/rustybgp) (`3492572`)** — `rustybgp-packet` + `rustybgp-table` on `rustc 1.100.1 --release` with `lto = true` and jemalloc, the allocator its daemon uses
- **[`osrg/gobgp`](https://github.com/osrg/gobgp) (`v3.12.0`)** — `pkg/packet/bgp` + `internal/pkg/table` on `go 1.18 darwin/arm64` with `-ldflags="-s -w"`

Each program discards a warmup pass, then takes its median pass (3 for the codec, 15 for the RIB). The tables show the median of five such runs, interleaved across implementations, in **nanoseconds per operation (lower is better)**.

- **IPv4 `UPDATE`:** identical **91-byte** RFC 4271 frame (4 prefixes, 4-byte ASNs, MED, LOCAL_PREF, 2 communities), 500,000 operations.
- **IPv6 MP-BGP `UPDATE`:** identical **131-byte** `MP_REACH_NLRI` frame (4 prefixes `/32`–`/128`), 500,000 operations. RustyBGP re-encodes it as 132 bytes because it always sets the extended-length flag.
- **RIB insert / withdraw:** **10,000 prefixes × 2 peers** (20,000 paths; `/24` for IPv4, `/48` for IPv6), using paths built before the timer starts.
- **Policy insert:** the same 20,000 IPv4 paths through a 2-statement import policy (reject `10.0.0.0/12 ge 24 le 24`, then match `10.0.0.0/8 ge 24 le 24` + community `65002:100` → set `local-pref 250`, add `65001:999`, `accept`). All three kept the same **5,904 destinations / 11,808 paths**.
- **Wire to table:** decode, validate, and insert 20,000 single-prefix `UPDATE`s. This is the closest to handling real traffic.

> [!NOTE]
> These are library microbenchmarks, not running daemons with live peers. `rustybgp-kernel` is Linux-only (`rtnetlink`), so its full daemon was not measured on macOS. The benchmark programs are not in this repository yet.

### Codec

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **IPv4 UPDATE decode** | **183** | 286 | 1,079 | 1.6× faster | 5.9× faster |
| **IPv4 UPDATE encode** | **64** | 119 | 757 | 1.8× faster | 11.8× faster |
| **IPv6 UPDATE decode** | **228** | 423 | 1,323 | 1.9× faster | 5.8× faster |
| **IPv6 UPDATE encode** | **86** | 134 | 869 | 1.6× faster | 10.1× faster |

### RIB & policy

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Wire to table** (IPv4) | **480** | 522 | 2,778 | 1.1× faster | 5.8× faster |
| **IPv4 insert** | **76** | 183 | 709 | 2.4× faster | 9.3× faster |
| **IPv6 insert** | **90** | 200 | 744 | 2.2× faster | 8.3× faster |
| **IPv4 policy insert** | **69** | 330 | 925 | 4.8× faster | 13.4× faster |
| **IPv4 withdraw**, unique attributes | **141** | 149 | 871 | about equal | 6.2× faster |
| **IPv4 withdraw**, shared attributes | 141 | **82** | — | 1.7× slower | — |
| **IPv6 withdraw**, unique attributes | 165 | **148** | 926 | 1.1× slower | 5.6× faster |
| **IPv6 withdraw**, shared attributes | 165 | **83** | — | 2.0× slower | — |

"Shared attributes" means all of a peer's routes point at one attribute set, which RustyBGP stores once. BloodyBGP keeps a copy per route, so its time is the same in both cases. GoBGP was not measured with shared attributes.

### Binary size

| Metric | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Stripped benchmark binary** | **0.30 MB** | 2.15 MB | 13.36 MB | 7.2× smaller | 44× smaller |

These are the benchmark programs, not the daemons. The full `bloodybgp` release binary is about 1.6 MB.

### What's behind the numbers

- **Decode:** BloodyBGP tracks duplicate attributes with a zero-alloc `u64` bitmask (codes `< 64`). RustyBGP allocates an `FnvHashSet` per `UPDATE`.
- **Encode:** BloodyBGP writes attribute headers and payloads directly into the output buffer, with no temporary allocations.
- **Policy:** BloodyBGP compiles policies into flat integer conditions and edits `Path` fields in place. RustyBGP matches communities with regular expressions.
- **Withdraw:** Bulk drops use a sequential bucket scan, and sparse drops use a per-peer reverse index. Sharing attribute sets between routes, as RustyBGP does, is the clearest next improvement.
- **Wire to table:** The lead over RustyBGP shrinks to about 9% once decode, validation, attribute copies, and insert are measured together, so the individual steps overstate the real-world difference.

## Known limitations

- **Control API has no authentication** and binds to the same address as BGP. Keep `BLOODYBGP_LISTEN` on loopback, or firewall the HTTP port.
- **IPv6 eBGP next hops are not rewritten**, so receivers must be able to reach the original next hop. The IPv4 eBGP next hop is always the router ID.
- **No timeout while waiting for `OPEN`:** a configured peer that connects but stays silent holds its session slot.
- **Peers without Route Refresh** keep their existing routes after import policy or ROA changes until they resend them or reset.
- **Only the first configured BMP collector is served**, and `StatsReport` messages are not sent.
- **Multiple RTR caches are not merged:** a full sync or expiry on one clears the VRPs learned from the others.
- **IPv6 peers appear as an internal `240.0.0.0/4` address** in RIB views and BMP.
- **Large tables:** each prefix is sent in its own `UPDATE`, the ROA table is copied for every received `UPDATE`, and `max_prefixes` checks slow down as the RIB grows.

## Project layout

```text
bloodybgp/
├── workspace.blood            # Workspace members and capability grants
├── package.blood              # Daemon manifest and entry point
├── package.lock               # Locked dependency versions
├── docs/assets/
│   ├── bloodybgp.svg          # Logo
│   ├── bloodybgp-demo.gif     # README animated preview
│   └── bloodybgp-demo.mp4     # Full 720p launch trailer with audio
├── examples/
│   └── bloodybgp.json         # Sample declarative daemon configuration
├── tools/
│   ├── bldctl/                # Standalone `bldctl` CLI entrypoint package
│   │   ├── package.blood
│   │   └── src/main.blood
│   └── wasm-video/            # Blood → WebAssembly video + audio renderer
└── src/
    ├── main.blood             # Daemon entrypoint, --config & env config
    ├── cli/bldctl.blood       # GoBGP-style CLI implementation
    ├── config/config.blood    # Declarative JSON config & atomic live reload
    ├── packet/codec.blood     # RFC 4271 wire codec, CIDR & 4-byte ASN helpers
    ├── rpki/
    │   ├── roa.blood          # Dual-stack ROA table & RFC 6811 validation
    │   └── rtr.blood          # RFC 8210 RTR v1/v0 codec & client FSM
    ├── bmp/bmp.blood          # RFC 7854 BMP v3 encoders & collector state
    ├── metrics/prometheus.blood # Prometheus 0.0.4 `/metrics` exporter
    ├── table/
    │   ├── rib.blood          # Dual-stack Adj-RIB-In / Loc-RIB & best-path selection
    │   └── policy.blood       # Route Policy Engine & pre-compiled chains
    ├── fsm/peer.blood         # Peer Finite State Machine
    ├── daemon/server.blood    # Shared state, concurrent TCP peering, RTR/BMP workers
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
        ├── bldctl_tests.blood
        ├── correctness_tests.blood
        ├── milestone5_tests.blood
        ├── reliability_tests.blood
        └── milestone6_tests.blood
```

## Issues & license

Found a bug or have an idea? Open an [issue](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

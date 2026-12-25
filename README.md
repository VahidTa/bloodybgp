<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 routing daemon written in Blood.**

[Documentation](docs/introduction.md) · [Architecture](docs/introduction.md#architecture) · [Quick start](#quick-start) · [What it does](#what-it-does) · [Benchmarks](#benchmarks) · [Known limitations](#known-limitations) · [Project layout](#project-layout)

</div>

> [!WARNING]
> **Early & experimental.** BloodyBGP is built on pre-alpha [Blood](https://github.com/anomalyco/blood) (`0.0.22`), which may still break between releases. It has a full control plane; installing routes in the Linux kernel is new and off by default.

BloodyBGP is a compact, readable BGP-4 daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to a small native binary with no garbage collector, all in Blood. Only one small type uses unsafe memory access: the buffer that reads the TTL of BFD packets. RFCs decide how it behaves; where they leave a choice, it follows GoBGP and RustyBGP.

<div align="center">
  <a href="docs/assets/bloodybgp-demo.mp4">
    <img src="docs/assets/bloodybgp-demo.gif" alt="BloodyBGP launch trailer (click for full 720p MP4 with audio)" width="560">
  </a>
  <br>
  <sub>12-second launch trailer rendered and audio-scored in pure Blood → WebAssembly — <a href="docs/assets/bloodybgp-demo.mp4">watch full 720p MP4 with audio</a> · <a href="tools/wasm-video/">source</a></sub>
</div>

## What it does

- **BGP-4 for IPv4 and IPv6** — multiprotocol BGP, 4-byte ASNs, route reflection, ADD-PATH, Route Refresh, standard/extended/large communities, connection collision handling, and RFC 7606 error handling.
- **[L3VPN, EVPN, Flowspec and BGP-LS](docs/address-families.md)** — receives, validates, reflects and originates these routes as a route reflector or controller. Each family is off until you enable it for a peer.
- **[VRFs](docs/vrf.md)** — import and export by route target, a label for each VRF, and a best route chosen over all route distinguishers. Customer routers can be peers in a VRF, and different customers can use the same addresses (RFC 4364).
- **[System routes](docs/system-routes.md)** — on Linux, installs the best routes in the kernel, checks that next hops are reachable, announces connected and static routes, and forwards VRF traffic with MPLS labels. Off until you enable it.
- **[Peer groups and dynamic neighbors](docs/peer-groups.md)** — share settings between peers, and accept every router in a prefix without configuring each one.
- **[Unnumbered peers](docs/unnumbered.md)** — on Linux, name an interface and BloodyBGP finds the router on it; IPv4 routes then use IPv6 next hops (RFC 8950).
- **[Route server](docs/route-server.md)** — for internet exchanges (RFC 7947): routes pass unchanged, and each client gets the best route it may use.
- **[BFD](docs/bfd.md)** — notices a dead path in three seconds by default, or a fraction of a second with shorter intervals, on one hop or several.
- **[Graceful Restart](docs/graceful-restart.md)** — keeps routes while a peer restarts, also after a `NOTIFICATION` (RFC 8538) and for hours or days with Long-Lived Graceful Restart (RFC 9494), and lets the daemon itself restart without losing routes.
- **[Route policies](docs/route-policies.md)** — prefix sets, AS paths, communities and RPKI state as conditions; changes apply without a session reset. RFC 8212 is available as an [opt-in setting](docs/configuration.md#require-policies-for-external-peers).
- **[RPKI origin validation](docs/rpki.md)** — static ROAs and RTR caches (RFC 8210). When the ROAs change, BloodyBGP does not ask the peers for their routes again (RFC 9324).
- **[Session protection](docs/tcp-md5.md)** — TCP MD5 passwords and [TTL security](docs/multihop-ttl.md), both on Linux.
- **Three ways to control it** — [`bldctl`](docs/bldctl.md), an [HTTP/JSON API](docs/http-api.md), and the [GoBGP v4 gRPC API](docs/grpc-api.md), so the `gobgp` v4 command works too. It handles 49 of the 59 gRPC calls; the others, such as MRT dumps and TCP-AO, answer `UNIMPLEMENTED`.
- **[API security](docs/api-security.md)** — one token protects both APIs, and the daemon refuses to open either on a non-loopback address without one. gRPC can use TLS.
- **[Monitoring](docs/monitoring.md)** — Prometheus metrics and BMP (RFC 7854) to any number of collectors.
- **[Declarative config](docs/configuration.md)** — one JSON file, validated as a whole and reloaded without dropping unchanged sessions.
- **Tested** — 462 tests, set to run on every push, plus live runs on Linux, most of them against GoBGP 3.12 and 4.12: sessions, TCP MD5, TTL security, Graceful Restart, unnumbered peers, a route server, BFD, kernel routes, labelled VRF traffic, customer routers in VRFs and a table of a million routes.

See [Supported RFCs](docs/supported-rfcs.md) for the full list, and [RFC differences](docs/rfc-support.md) for what is missing and where it deliberately differs from GoBGP and RustyBGP.

## Quick start

First, install [Blood](https://github.com/anomalyco/blood) if you haven't already:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh &&
  sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
```

Then build BloodyBGP and start it:

```sh
git clone https://github.com/VahidTa/bloodybgp && cd bloodybgp
blood pkg fetch
blood build --release bloodybgp.main -o bloodybgp
blood build --release bldctl.main -o bldctl
sudo ./bloodybgp
```

It listens on loopback only: BGP on `127.0.0.1:179`, the HTTP API on port `8080` and the gRPC API on port `50051`. Port 179 needs administrator rights; `BLOODYBGP_PORT=1790 ./bloodybgp` runs without them. In a second terminal:

```sh
./bldctl neighbor add 10.0.0.2 as 65002 --desc edge
./bldctl global rib add 203.0.113.0/24 nexthop 192.0.2.1 --community 65001:100
./bldctl neighbor
./bldctl global rib
```

To connect two routers and exchange a route, follow [First BGP session](docs/first-session.md). To accept BGP from other machines, set the listen address and either a token or a loopback address for the HTTP API; see [Settings](docs/configuration.md) and [API security](docs/api-security.md).

## Use it as a library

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

Two speakers can also run a whole session in memory, and the HTTP API can be called without a port; see [`src/tests/api_tests.blood`](src/tests/api_tests.blood).

## Benchmarks

Measured in December 2026 on an **Apple M1 (`arm64`)** across three implementations:
- **BloodyBGP** — `blood 0.0.22 --release`
- **[`osrg/rustybgp`](https://github.com/osrg/rustybgp) (`3492572`)** — `rustybgp-packet` + `rustybgp-table` on `rustc 1.100.1 --release` with `lto = true` and jemalloc, the allocator its daemon uses
- **[`osrg/gobgp`](https://github.com/osrg/gobgp) (`v3.12.0`)** — `pkg/packet/bgp` + `internal/pkg/table` on `go 1.18 darwin/arm64` with `-ldflags="-s -w"`

Each program discards a warmup pass, then takes its median pass (3 for the codec, 15 for the RIB). The tables show the median of nine such runs, interleaved across implementations, in **nanoseconds per operation (lower is better)**.

- **IPv4 `UPDATE`:** identical **91-byte** RFC 4271 frame (4 prefixes, 4-byte ASNs, MED, LOCAL_PREF, 2 communities), 500,000 operations.
- **IPv6 MP-BGP `UPDATE`:** identical **131-byte** `MP_REACH_NLRI` frame (4 prefixes `/32`–`/128`), 500,000 operations. RustyBGP re-encodes it as 132 bytes because it always sets the extended-length flag.
- **RIB insert / withdraw:** **10,000 prefixes × 2 peers** (20,000 paths; `/24` for IPv4, `/48` for IPv6), using paths built before the timer starts.
- **Policy insert:** the same 20,000 IPv4 paths through a 2-statement import policy (reject `10.0.0.0/12 ge 24 le 24`, then match `10.0.0.0/8 ge 24 le 24` + community `65002:100` → set `local-pref 250`, add `65001:999`, `accept`). All three kept the same **5,904 destinations / 11,808 paths**.
- **Wire to table:** decode, validate, and insert 20,000 single-prefix `UPDATE`s. This is the closest to handling real traffic.

> [!NOTE]
> These are library microbenchmarks, not running daemons with live peers. `rustybgp-kernel` is Linux-only (`rtnetlink`), so its full daemon was not measured on macOS. The programs are in [`docs/benchmarks/`](docs/benchmarks/README.md), with one script that fetches, builds and runs all three.
>
> The withdraw values are the average for two peers. BloodyBGP removes the routes of the last peer in one step. Thus, these values are not the time to withdraw one route.

### Codec

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **IPv4 UPDATE decode** | **163** | 288 | 1,082 | 1.8× faster | 6.7× faster |
| **IPv4 UPDATE encode** | **62** | 120 | 759 | 1.9× faster | 12.2× faster |
| **IPv6 UPDATE decode** | **195** | 422 | 1,316 | 2.2× faster | 6.7× faster |
| **IPv6 UPDATE encode** | **68** | 134 | 860 | 2.0× faster | 12.7× faster |

### RIB & policy

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Wire to table** (IPv4) | **387** | 522 | 2,843 | 1.3× faster | 7.3× faster |
| **IPv4 insert** | **64** | 174 | 727 | 2.7× faster | 11.3× faster |
| **IPv6 insert** | **56** | 193 | 762 | 3.4× faster | 13.6× faster |
| **IPv4 policy insert** | **68** | 330 | 953 | 4.9× faster | 14.0× faster |
| **IPv4 withdraw**, unique attributes | **52** | 146 | 889 | 2.8× faster | 17.1× faster |
| **IPv4 withdraw**, shared attributes | **52** | 82 | — | 1.6× faster | — |
| **IPv6 withdraw** | **53** | 140 | 969 | 2.7× faster | 18.4× faster |
| **IPv6 withdraw**, shared attributes | **53** | 80 | — | 1.5× faster | — |

"Shared attributes" means all of a peer's routes point at one attribute set, which RustyBGP stores once. BloodyBGP does the same for the routes that arrive in one `UPDATE`. Its figures here are for routes with separate attributes in both rows; with 50 routes per `UPDATE`, removing a peer takes 9 ns per route. GoBGP was not measured with shared attributes.

### IPv6 with larger tables

A second set of programs, in nanoseconds **per route**, two peers unless stated, against GoBGP **4.12.0** (Go 1.25) and the same RustyBGP. Same machine, median of nine interleaved runs.

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| Export 10,000 routes to an eBGP peer | **240** | 343 | 2,043 | 1.4× faster | 8.5× faster |
| Replace 10,000 best paths | **114** | 283 | 680 | 2.5× faster | 5.9× faster |
| Wire to table, 100,000 routes, 1 per `UPDATE` | **425** | 835 | 2,789 | 2.0× faster | 6.6× faster |
| Wire to table, 100,000 routes, 50 per `UPDATE` | **72** | 450 | 833 | 6.2× faster | 11.5× faster |
| Insert 100,000 routes | **88** | 447 | 569 | 5.1× faster | 6.4× faster |
| Export 100,000 routes to an eBGP peer | **253** | 547 | 2,205 | 2.2× faster | 8.7× faster |
| Remove a peer with 100,000 routes | **72** | 492 | 477 | 6.8× faster | 6.6× faster |
| Insert 10,000 prefixes from 8 peers | **97** | 318 | 730 | 3.3× faster | 7.5× faster |

"Remove a peer" here and "withdraw" above are averages over removing both peers, and BloodyBGP clears the table in one step when the last peer goes. Withdrawing the 100,000 routes one at a time takes BloodyBGP 133 ns per route and RustyBGP 291. GoBGP is timed removing a peer's routes one at a time. RustyBGP's export rules are copied into its program, because its daemon does not build on macOS.

### Binary size

| Metric | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Stripped benchmark binary** | **0.38 MB** | 2.15 MB | 13.36 MB | 5.6× smaller | 35× smaller |

These are the benchmark programs, not the daemons. The full `bloodybgp` release binary is about 6.3 MB, including the gRPC and TLS code; `bldctl` is about 2.7 MB.

### What's behind the numbers

- **Decode:** BloodyBGP tracks duplicate attributes with a zero-alloc `u64` bitmask (codes `< 64`). RustyBGP allocates an `FnvHashSet` per `UPDATE`.
- **Encode:** BloodyBGP writes attribute headers and payloads directly into the output buffer, with no temporary allocations.
- **Policy:** BloodyBGP compiles policies into flat integer conditions and edits `Path` fields in place. A prefix set is searched, not scanned: 10,000 prefixes take about 52 ns per route, 100 take 24. RustyBGP matches communities with regular expressions.
- **Route table:** IPv4 and IPv6 use the same storage. Attributes are stored once per `UPDATE`, and a route is a small fixed-size record that is ranked without following pointers. The routes of a peer form a list, so losing a peer never scans the table.
- **Memory:** the whole daemon uses about 70 MB with 200,000 IPv4 routes on Linux when they arrive 900 per `UPDATE`. Routes with separate attributes need more.
- **Wire to table:** The lead over RustyBGP for IPv4 is about 35% once decode, validation, attribute copies, and insert are measured together, so the individual steps overstate the real-world difference.

## Known limitations

- **[System routes](docs/system-routes.md#limits) are Linux-only**, with one next hop per prefix (no ECMP). While they are off, BloodyBGP does not check that a next hop is reachable.
- **The HTTP API has no TLS**, so its token crosses the network in the clear. Keep it on loopback or behind a TLS proxy. gRPC TLS uses Blood's own TLS package, which is an unaudited pre-alpha.
- **No TLS client certificates.** The gRPC API accepts only a token as login.
- **TCP MD5 and TTL security work on Linux only**, and TCP-AO is not supported.
- **Rejected routes are not stored.** A new import policy asks the peer for its routes again; a peer without Route Refresh needs a session reset.
- **[Unnumbered peers](docs/unnumbered.md#limits) are Linux-only.**

[Performance and limits](docs/limits.md) has the full list.

## Project layout

```text
bloodybgp/
├── workspace.blood            # Workspace members and capability grants
├── package.blood              # Daemon manifest and entry point
├── package.lock               # Locked dependency versions
├── book.toml                  # Settings of the documentation site
├── docs/                      # Documentation (mdBook), logo and launch trailer
│   ├── benchmarks/            # Benchmarks against RustyBGP and GoBGP, with their Rust and Go programs
│   └── video/                 # Script that writes the frames of the trailer to a video file
├── examples/
│   └── bloodybgp.json         # Sample declarative daemon configuration
├── tools/
│   ├── bldctl/                # Standalone `bldctl` CLI entrypoint package
│   │   ├── package.blood
│   │   └── src/main.blood
│   └── wasm-video/            # Launch trailer in Blood, compiled to WebAssembly
└── src/
    ├── main.blood             # Daemon entrypoint, --config & env config
    ├── cli/                   # `bldctl` commands
    ├── config/
    │   ├── config.blood       # Declarative JSON config & atomic live reload
    │   └── peer_config.blood, peer_groups.blood
    ├── packet/
    │   ├── codec.blood        # RFC 4271 wire codec, CIDR & 4-byte ASN helpers
    │   ├── nlri.blood         # Shared code for the non-unicast families
    │   ├── bfd.blood          # BFD control packets
    │   ├── long_lived.blood   # Long-Lived Graceful Restart capability
    │   └── vpn.blood, evpn.blood, flowspec.blood, bgpls.blood
    ├── rpki/
    │   ├── roa.blood          # Dual-stack ROA table & RFC 6811 validation
    │   └── rtr.blood          # RFC 8210 RTR v1/v0 codec & client FSM
    ├── bmp/bmp.blood          # RFC 7854 BMP v3 encoders & collector state
    ├── metrics/prometheus.blood # Prometheus 0.0.4 `/metrics` exporter
    ├── kernel/
    │   ├── netlink.blood      # Linux rtnetlink messages
    │   └── cmsg.blood         # Control messages of sockets
    ├── table/
    │   ├── rib.blood          # Dual-stack Adj-RIB-In / Loc-RIB & best-path selection
    │   ├── unicast_table.blood # Storage of the IPv4 and IPv6 routes, with shared attributes
    │   ├── next_hop.blood     # Which next hops can be reached
    │   ├── route_server.blood # Tables and export rules of a route server
    │   ├── long_lived.blood   # Long-lived stale routes
    │   ├── received.blood     # Routes before import policy, for some peers
    │   ├── hop6.blood         # IPv6 next hops of IPv4 routes
    │   ├── vrf.blood          # Route targets, route distinguishers and labels
    │   ├── customer_route.blood # Routes of customer routers in a VRF
    │   ├── family_rib.blood   # RIB for the non-unicast families
    │   ├── ranking.blood      # Best-path order when MEDs differ
    │   ├── unicast_export.blood # What a peer is sent: next hop, MED, communities, size
    │   ├── prefix_index.blood # Fast search in prefix sets
    │   └── policy.blood       # Route Policy Engine & pre-compiled chains
    ├── fsm/
    │   ├── peer.blood         # Peer Finite State Machine
    │   ├── cease.blood        # Cease messages and Hard Reset
    │   └── bfd.blood          # BFD state machine
    ├── daemon/
    │   ├── server.blood       # Shared state and concurrent TCP peering
    │   ├── peer_update.blood  # Changing the settings of a peer
    │   ├── peer_group.blood, dynamic.blood # Peer groups and dynamic neighbors
    │   ├── unnumbered.blood, unnumbered_task.blood # Finding the router on a link
    │   ├── route_server.blood # What each route server client gets, and when
    │   ├── send_queue.blood   # Sending large tables in portions
    │   ├── policy_use.blood   # Which policies and prefix sets are in use
    │   ├── policy_cache.blood # Compiled policies, shared by the peers and kept until they change
    │   ├── bfd.blood, bfd_task.blood # BFD sessions
    │   ├── received_routes.blood # For which peers they are kept
    │   ├── restart.blood      # Graceful Restart of the daemon itself
    │   ├── long_lived.blood   # Long-Lived Graceful Restart of the peers
    │   ├── families.blood     # Session handling for the non-unicast families
    │   ├── vrf.blood          # VRFs and the route each one uses
    │   ├── vrf_peer.blood, vrf_listener.blood # Customer routers as peers in a VRF
    │   ├── fib.blood          # Which routes belong in the kernel, and which come from it
    │   ├── fib_task.blood     # The task that talks to the kernel
    │   ├── session_rules.blood # Collisions, next hops, RFC 8212, message size
    │   ├── rtr_client.blood   # Lasting RTR connections, one VRP set per cache
    │   ├── bmp_client.blood   # Connections to the BMP collectors
    │   ├── bmp_feed.blood     # Pre- and post-policy BMP feed and snapshots
    │   └── tcp_md5.blood      # TCP MD5 keys for listeners and dials
    ├── api/
    │   ├── http.blood         # HTTP/JSON control API
    │   ├── families.blood     # JSON form of the non-unicast families
    │   ├── peer_groups.blood  # Peer groups and dynamic neighbors
    │   └── auth.blood         # Bearer-token checks for HTTP and gRPC
    ├── bench/                 # Benchmark programs of BloodyBGP
    ├── grpc/                  # gRPC server, handlers, .proto files, generated code
    └── tests/                 # Unit, loopback, and end-to-end tests
```

## Issues & license

Found a bug or have an idea? Open an [issue](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

<div align="center">

<img src="docs/assets/bloodybgp.svg" alt="BloodyBGP" width="460">

**A fast BGP-4 routing daemon written in Blood.**

[Documentation](docs/introduction.md) · [Quick start](#quick-start) · [What it does](#what-it-does) · [Benchmarks](#benchmarks) · [Known limitations](#known-limitations) · [Project layout](#project-layout)

</div>

> [!WARNING]
> **Early & experimental.** BloodyBGP is built on pre-alpha [Blood](https://github.com/anomalyco/blood) (`0.0.22`), which may still break between releases. It has a full control plane; installing routes in the Linux kernel is new and off by default.

BloodyBGP is a compact, readable BGP-4 daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp). It compiles to a small native binary with no garbage collector and no `unsafe` code. RFCs decide how it behaves; where they leave a choice, it follows GoBGP and RustyBGP.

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
- **[VRFs](docs/vrf.md)** — import and export by route target, a label for each VRF, and a best route chosen over all route distinguishers.
- **[System routes](docs/system-routes.md)** — on Linux, installs the best routes in the kernel, checks that next hops are reachable, announces connected and static routes, and forwards VRF traffic with MPLS labels. Off until you enable it.
- **[Graceful Restart](docs/graceful-restart.md)** — keeps routes while a peer restarts, and lets the daemon itself restart without losing routes.
- **[Route policies](docs/route-policies.md)** — prefix sets, AS paths, communities and RPKI state as conditions; changes apply without a session reset. RFC 8212 is available as an [opt-in setting](docs/configuration.md#require-policies-for-external-peers).
- **[RPKI origin validation](docs/rpki.md)** — static ROAs and RTR caches (RFC 8210).
- **[Session protection](docs/tcp-md5.md)** — TCP MD5 passwords and [TTL security](docs/multihop-ttl.md), both on Linux.
- **Three ways to control it** — [`bldctl`](docs/bldctl.md), an [HTTP/JSON API](docs/http-api.md), and the [GoBGP v4 gRPC API](docs/grpc-api.md), so the `gobgp` v4 command works too. It handles 42 of the 59 gRPC calls; the others, such as peer groups, answer `UNIMPLEMENTED`.
- **[API security](docs/api-security.md)** — one token protects both APIs, and the daemon refuses to open either on a non-loopback address without one. gRPC can use TLS.
- **[Monitoring](docs/monitoring.md)** — Prometheus metrics and BMP (RFC 7854) to any number of collectors.
- **[Declarative config](docs/configuration.md)** — one JSON file, validated as a whole and reloaded without dropping unchanged sessions.
- **Tested** — 292 tests, plus live runs against GoBGP 3.12 and 4.12 for sessions, TCP MD5, TTL security, Graceful Restart, kernel routes and labelled VRF traffic.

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
./bloodybgp
```

It listens on loopback only: BGP on `127.0.0.1:1790`, the HTTP API on port `8080` and the gRPC API on port `50051`. In a second terminal:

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
> These are library microbenchmarks, not running daemons with live peers. `rustybgp-kernel` is Linux-only (`rtnetlink`), so its full daemon was not measured on macOS. The benchmark programs are not in this repository yet.

### Codec

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **IPv4 UPDATE decode** | **161** | 285 | 1,074 | 1.8× faster | 6.7× faster |
| **IPv4 UPDATE encode** | **64** | 118 | 755 | 1.9× faster | 11.9× faster |
| **IPv6 UPDATE decode** | **193** | 428 | 1,308 | 2.2× faster | 6.8× faster |
| **IPv6 UPDATE encode** | **63** | 133 | 859 | 2.1× faster | 13.7× faster |

### RIB & policy

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Wire to table** (IPv4) | **377** | 514 | 2,836 | 1.4× faster | 7.5× faster |
| **IPv4 insert** | **58** | 177 | 720 | 3.0× faster | 12.4× faster |
| **IPv6 insert** | **63** | 194 | 750 | 3.1× faster | 12.0× faster |
| **IPv4 policy insert** | **64** | 326 | 950 | 5.1× faster | 14.9× faster |
| **IPv4 withdraw**, unique attributes | **52** | 144 | 894 | 2.8× faster | 17.1× faster |
| **IPv4 withdraw**, shared attributes | **52** | 82 | — | 1.6× faster | — |
| **IPv6 withdraw** | **53** | 141 | 937 | 2.7× faster | 17.8× faster |
| **IPv6 withdraw**, shared attributes | **53** | 80 | — | 1.5× faster | — |

"Shared attributes" means all of a peer's routes point at one attribute set, which RustyBGP stores once. BloodyBGP does the same for the routes that arrive in one `UPDATE`. Its figures here are for routes with separate attributes in both rows; with 50 routes per `UPDATE`, IPv4 withdraw takes 8 ns. GoBGP was not measured with shared attributes.

### IPv6 with larger tables

A second set of programs, in nanoseconds **per route**, two peers unless stated, against GoBGP **4.12.0** (Go 1.25) and the same RustyBGP. Same machine, median of nine interleaved runs.

| Workload | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| Export 10,000 routes to an eBGP peer | **229** | 351 | 2,020 | 1.5× faster | 8.8× faster |
| Replace 10,000 best paths | **112** | 294 | 662 | 2.6× faster | 5.9× faster |
| Wire to table, 100,000 routes, 1 per `UPDATE` | **422** | 837 | 2,803 | 2.0× faster | 6.6× faster |
| Wire to table, 100,000 routes, 50 per `UPDATE` | **73** | 452 | 838 | 6.2× faster | 11.5× faster |
| Insert 100,000 routes | **90** | 449 | 506 | 5.0× faster | 5.6× faster |
| Export 100,000 routes to an eBGP peer | **242** | 553 | 2,187 | 2.3× faster | 9.0× faster |
| Remove a peer with 100,000 routes | **73** | 490 | 508 | 6.7× faster | 7.0× faster |
| Insert 10,000 prefixes from 8 peers | **98** | 318 | 694 | 3.3× faster | 7.1× faster |

"Remove a peer" here and "withdraw" above are averages over removing both peers, and BloodyBGP clears the table in one step when the last peer goes. Removing just one of two IPv4 peers takes 54 ns per route with separate attributes, or 14 ns with 50 routes per `UPDATE`. GoBGP is timed removing a peer's routes one at a time. RustyBGP's export rules are copied into its program, because its daemon does not build on macOS.

### Binary size

| Metric | BloodyBGP | RustyBGP | GoBGP | vs RustyBGP | vs GoBGP |
|---|---:|---:|---:|---|---|
| **Stripped benchmark binary** | **0.37 MB** | 2.15 MB | 13.36 MB | 5.9× smaller | 36× smaller |

These are the benchmark programs, not the daemons. The full `bloodybgp` release binary is about 5.9 MB, including the gRPC and TLS code; `bldctl` is about 2.6 MB.

### What's behind the numbers

- **Decode:** BloodyBGP tracks duplicate attributes with a zero-alloc `u64` bitmask (codes `< 64`). RustyBGP allocates an `FnvHashSet` per `UPDATE`.
- **Encode:** BloodyBGP writes attribute headers and payloads directly into the output buffer, with no temporary allocations.
- **Policy:** BloodyBGP compiles policies into flat integer conditions and edits `Path` fields in place. RustyBGP matches communities with regular expressions.
- **Route table:** IPv4 and IPv6 use the same storage. Attributes are stored once per `UPDATE`, and a route is a small fixed-size record that is ranked without following pointers. The routes of a peer form a list, so losing a peer never scans the table.
- **Memory:** the whole daemon uses about 70 MB with 200,000 IPv4 routes on Linux when they arrive 900 per `UPDATE`. Routes with separate attributes need more.
- **Wire to table:** The lead over RustyBGP for IPv4 is about 36% once decode, validation, attribute copies, and insert are measured together, so the individual steps overstate the real-world difference.

## Known limitations

- **[System routes](docs/system-routes.md#limits) are Linux-only**, with one next hop per prefix (no ECMP). While they are off, BloodyBGP does not check that a next hop is reachable.
- **The HTTP API has no TLS**, so its token crosses the network in the clear. Keep it on loopback or behind a TLS proxy. gRPC TLS uses Blood's own TLS package, which is an unaudited pre-alpha.
- **No TLS client certificates.** The gRPC API accepts only a token as login.
- **TCP MD5 and TTL security work on Linux only**, and TCP-AO is not supported.
- **Rejected routes are not stored.** A new import policy asks the peer for its routes again; a peer without Route Refresh needs a session reset.
- **Large tables:** each prefix is sent in its own `UPDATE`.

[Performance and limits](docs/limits.md) has the full list.

## Project layout

```text
bloodybgp/
├── workspace.blood            # Workspace members and capability grants
├── package.blood              # Daemon manifest and entry point
├── package.lock               # Locked dependency versions
├── book.toml                  # Settings of the documentation site
├── docs/                      # Documentation (mdBook), logo and launch trailer
├── examples/
│   └── bloodybgp.json         # Sample declarative daemon configuration
├── tools/
│   ├── bldctl/                # Standalone `bldctl` CLI entrypoint package
│   │   ├── package.blood
│   │   └── src/main.blood
│   └── wasm-video/            # Blood → WebAssembly video + audio renderer
└── src/
    ├── main.blood             # Daemon entrypoint, --config & env config
    ├── cli/                   # `bldctl` commands
    ├── config/config.blood    # Declarative JSON config & atomic live reload
    ├── packet/
    │   ├── codec.blood        # RFC 4271 wire codec, CIDR & 4-byte ASN helpers
    │   ├── nlri.blood         # Shared code for the non-unicast families
    │   └── vpn.blood, evpn.blood, flowspec.blood, bgpls.blood
    ├── rpki/
    │   ├── roa.blood          # Dual-stack ROA table & RFC 6811 validation
    │   └── rtr.blood          # RFC 8210 RTR v1/v0 codec & client FSM
    ├── bmp/bmp.blood          # RFC 7854 BMP v3 encoders & collector state
    ├── metrics/prometheus.blood # Prometheus 0.0.4 `/metrics` exporter
    ├── kernel/netlink.blood   # Linux rtnetlink messages
    ├── table/
    │   ├── rib.blood          # Dual-stack Adj-RIB-In / Loc-RIB & best-path selection
    │   ├── unicast_table.blood # Storage of the IPv4 and IPv6 routes, with shared attributes
    │   ├── next_hop.blood     # Which next hops can be reached
    │   ├── vrf.blood          # Route targets, route distinguishers and labels
    │   ├── family_rib.blood   # RIB for the non-unicast families
    │   ├── ranking.blood      # Best-path order when MEDs differ
    │   ├── unicast_export.blood # What a peer is sent: next hop, MED, communities, size
    │   └── policy.blood       # Route Policy Engine & pre-compiled chains
    ├── fsm/peer.blood         # Peer Finite State Machine
    ├── daemon/
    │   ├── server.blood       # Shared state and concurrent TCP peering
    │   ├── peer_update.blood  # Changing the settings of a peer
    │   ├── restart.blood      # Graceful Restart of the daemon itself
    │   ├── families.blood     # Session handling for the non-unicast families
    │   ├── vrf.blood          # VRFs and the route each one uses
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
    │   └── auth.blood         # Bearer-token checks for HTTP and gRPC
    ├── grpc/                  # gRPC server, handlers, .proto files, generated code
    └── tests/                 # Unit, loopback, and end-to-end tests
```

## Issues & license

Found a bug or have an idea? Open an [issue](https://github.com/VahidTa/bloodybgp/issues).

BloodyBGP is [MIT licensed](LICENSE).

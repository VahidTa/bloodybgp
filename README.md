# bloodbgp

A core RFC 4271 BGP-4 routing daemon inspired by [RustyBGP](https://github.com/osrg/rustybgp), written in [Blood](https://github.com/anomalyco/blood).

## Features

- **Wire codec (`packet.blood`)**: RFC 4271 `OPEN`, `UPDATE`, `KEEPALIVE`, and `NOTIFICATION` encoding/decoding, IPv4 CIDR helpers (`/0`–`/32`), extended-length attributes, and 4-byte ASN support (RFC 6793 / `AS_TRANS`).
- **RIB & best-path selection (`table.blood`)**: Adj-RIB-In, Loc-RIB, RFC 4271 §9.1.2.2 7-step tie-breaking (`LOCAL_PREF`, `AS_PATH` length with `AS_SET = 1`, `ORIGIN`, `MED`, eBGP vs iBGP, router-id, peer IP), AS-loop filtering, eBGP AS-prepending/next-hop rewrite, and iBGP split-horizon.
- **Finite State Machine (`fsm.blood`)**: RFC 4271 `Idle` → `Connect`/`Active` → `OpenSent` → `OpenConfirm` → `Established` transitions, `OPEN` validation, hold-time negotiation, and `NOTIFICATION` generation.
- **Daemon & TCP peering (`daemon.blood`, `main.blood`)**: Shared mutex-protected daemon state, passive BGP-4 TCP accept/frame loop, and concurrent HTTP control API.
- **HTTP/JSON control API (`api.blood`)**: Built on Blood's `http.App` (`GET /`, `GET /global`, `GET/POST /peers`, `DELETE /peers/{ip}`, `GET/POST/DELETE /rib`).
- **Offline tests (`*_tests.blood`)**: Codec round-trip tests, all 7 best-path tie-breakers, FSM transitions/errors, HTTP API tests, and an end-to-end two-speaker wire-byte session convergence test.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BLOODBGP_AS` | `65001` | Local AS number |
| `BLOODBGP_ROUTER_ID` | `1.1.1.1` | BGP Identifier (IPv4) |
| `BLOODBGP_PORT` | `1790` | BGP-4 TCP listen port |
| `BLOODBGP_HTTP_PORT` | `8080` | HTTP control API port |

## Build, Test, and Run

```sh
blood check
blood test
blood run
```

Example control API calls:

```sh
curl http://127.0.0.1:8080/global
curl -X POST http://127.0.0.1:8080/peers -H "Content-Type: application/json" \
  -d '{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}'
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24","next_hop":"192.0.2.1","communities":["65001:100"]}'
curl http://127.0.0.1:8080/rib
```

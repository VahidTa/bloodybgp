<img src="assets/bloodybgp.svg" alt="BloodyBGP" width="460">

# Introduction

BloodyBGP is a BGP-4 routing daemon in the Blood programming language.

BloodyBGP connects to other BGP routers. It receives routes from them, selects the best routes, and sends the best routes to other routers.

> **Warning:** BloodyBGP is experimental. Blood is a pre-alpha language and can change between releases. Do not use BloodyBGP in a network that must not fail.

## Functions

- BGP sessions on IPv4 and IPv6
- IPv4 and IPv6 unicast routes
- L3VPN, EVPN, Flowspec, and BGP-LS routes
- Route reflection
- Graceful Restart and ADD-PATH
- Route policies for import and export
- RPKI origin validation
- TCP MD5 passwords on Linux
- An HTTP API, a gRPC API, and the `bldctl` command
- Prometheus metrics and BMP

## What BloodyBGP does not do

BloodyBGP does not change the routing table of the operating system. It does not forward traffic. Use it as a route reflector, a route controller, or a tool to monitor routes.

## Where to start

1. Obey the instructions in [Installation](installation.md).
2. Make your [first BGP session](first-session.md).
3. Read [Concepts](concepts.md) if BGP is new to you.

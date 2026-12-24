<img src="assets/bloodybgp.svg" alt="BloodyBGP" width="460">

# Introduction

BloodyBGP is a BGP-4 routing daemon in the Blood programming language.

BloodyBGP connects to other BGP routers. It receives routes from them, selects the best routes, and sends the best routes to other routers.

> **Warning:** BloodyBGP is experimental. Blood is a pre-alpha language and can change between releases. Do not use BloodyBGP in a network that must not fail.

## Functions

- BGP sessions on IPv4 and IPv6
- IPv4 and IPv6 unicast routes
- L3VPN, EVPN, Flowspec, and BGP-LS routes
- [VRFs](vrf.md)
- [Routes in the Linux kernel](system-routes.md)
- Route reflection
- Graceful Restart and ADD-PATH
- Route policies for import and export
- RPKI origin validation
- TCP MD5 passwords on Linux
- An HTTP API, a gRPC API, and the `bldctl` command
- Prometheus metrics and BMP

## Where to use BloodyBGP

Use BloodyBGP as a route reflector, a route controller, or a tool to monitor routes. By default, it does not change the routing table of the operating system. On Linux, it can also install the routes in the kernel. Refer to [System routes](system-routes.md).

## Where to start

1. Obey the instructions in [Installation](installation.md).
2. Make your [first BGP session](first-session.md).
3. Read [Concepts](concepts.md) if BGP is new to you.

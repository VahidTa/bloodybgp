# Performance and limits

## Performance

The tables compare BloodyBGP with RustyBGP (`3492572`) and GoBGP (3.12.0) on an Apple M1 computer. The values are nanoseconds for each operation. A lower value is better.

| Operation | BloodyBGP | RustyBGP | GoBGP |
|---|---:|---:|---:|
| Decode an IPv4 UPDATE message | 163 | 288 | 1082 |
| Encode an IPv4 UPDATE message | 62 | 120 | 759 |
| Decode an IPv6 UPDATE message | 195 | 422 | 1316 |
| Encode an IPv6 UPDATE message | 68 | 134 | 860 |
| Decode an UPDATE message and add its route | 387 | 522 | 2843 |
| Add an IPv4 route | 64 | 174 | 727 |
| Add an IPv6 route | 56 | 193 | 762 |
| Add an IPv4 route with a policy | 68 | 330 | 953 |
| Remove an IPv4 route | 52 | 146 | 889 |
| Remove an IPv6 route | 53 | 140 | 969 |

RustyBGP removes routes in approximately 81 nanoseconds if all routes of a peer have the same attributes. It keeps such attributes only one time. BloodyBGP does the same for the routes of one UPDATE message, and then removes a route in approximately 9 nanoseconds.

The values for "Remove" are the average for two peers. BloodyBGP removes the routes of the last peer in one step. Thus, these values are not the time to withdraw one route.

GoBGP 3.12.0 is not the newest version. The IPv6 tests in the [README](https://github.com/VahidTa/bloodybgp#benchmarks) use GoBGP 4.12.0.

On Linux, the daemon uses approximately 70 MB of memory for 200,000 IPv4 routes, if each UPDATE message has 900 routes. Routes with different attributes use more memory.

> **Note:** These tests measure the libraries, not daemons with peers. Results on your computer can be different. To do the tests, refer to the [benchmark instructions](https://github.com/VahidTa/bloodybgp/blob/main/docs/benchmarks/README.md).

## Limits

### Network

- BloodyBGP installs routes in the kernel only on Linux, and only one path for each prefix. Refer to [System routes](system-routes.md#limits).
- If system routes are disabled, BloodyBGP does not examine if a next hop is reachable.
- There are a maximum of 100 dynamic neighbors by default. Refer to [Peer groups and dynamic neighbors](peer-groups.md#limits-against-attacks).
- A peer in a [VRF](vrf.md#limits) must be an external peer with IPv4 unicast and IPv6 unicast.
- On an IPv6 session, a peer must accept [IPv6 next hops](unnumbered.md#ipv4-routes-with-an-ipv6-next-hop), or the interface must have an IPv4 address. If not, BloodyBGP does not send the IPv4 routes that need its own address. Only Linux supplies the IPv4 address of the interface.
- A [route server](route-server.md) client cannot be an unnumbered peer.
- [Unnumbered peers](unnumbered.md#limits) operate only on Linux.
- IPv6 routes on an IPv4 session have the IPv4 address in an IPv6 format (`::ffff:a.b.c.d`) as the next hop.

### Policies

- BloodyBGP keeps the received unicast routes [only for some peers](route-policies.md#received-routes). For the other peers, it uses Route Refresh after a change of an import policy.
- For L3VPN, EVPN, flowspec, and BGP-LS, BloodyBGP does not keep the received routes. If a peer with these families does not support Route Refresh, reset the session to apply a new import policy.

### Security

- The HTTP API does not have TLS.
- The TLS package for the gRPC API is a pre-alpha version.
- The gRPC API does not support TLS client certificates.
- TCP MD5 passwords and TTL security operate only on Linux.

### Large tables

- BloodyBGP puts routes with the same attributes into one UPDATE message. It sends a large table in parts, and it makes the next part only after the peer received the last one. Thus, a slow peer does not use much memory.
- If more than `max_tx_bytes` bytes wait for a peer, BloodyBGP resets the session. The default is 16 MiB.
- The size of a [prefix set](route-policies.md) has only a small effect on the speed of a policy. On an Apple M1, a policy used approximately 25 nanoseconds for each route with 100 prefixes, and 50 nanoseconds with 10,000 prefixes.
- On Linux in a virtual machine, a peer received a table of 999,966 IPv4 routes in approximately 5 seconds. The daemon used a maximum of approximately 220 MB of memory.

### Software

- Blood 0.0.22 is a pre-alpha version. New versions can be incompatible.
- BloodyBGP does not save the routes that you add with an API. Add them again after a restart.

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

The values for "Remove" are the average for two peers. BloodyBGP removes the routes of the last peer in one step.

On Linux, the daemon uses approximately 70 MB of memory for 200,000 IPv4 routes, if each UPDATE message has 900 routes. Routes with different attributes use more memory.

> **Note:** These tests measure the libraries, not daemons with peers. Results on your computer can be different. To do the tests, refer to the [benchmark instructions](https://github.com/VahidTa/bloodybgp/blob/main/bench/README.md).

## Limits

### Network

- BloodyBGP installs routes in the kernel only on Linux, and only one path for each prefix. Refer to [System routes](system-routes.md#limits).
- If system routes are disabled, BloodyBGP does not examine if a next hop is reachable.
- There are a maximum of 100 dynamic neighbors by default. Refer to [Peer groups and dynamic neighbors](peer-groups.md#limits-against-attacks).
- A peer cannot be a member of a [VRF](vrf.md#limits).
- IPv4 routes on an IPv6 session have the router ID as the next hop. To use the IPv6 address, set [`extended_next_hop`](unnumbered.md#ipv4-routes-with-an-ipv6-next-hop).
- A policy cannot set an IPv6 next hop for an IPv4 route.
- A [route server](route-server.md) client cannot be an unnumbered peer.
- [Unnumbered peers](unnumbered.md#limits) operate only on Linux.
- IPv6 routes on an IPv4 session have the IPv4 address in an IPv6 format (`::ffff:a.b.c.d`) as the next hop.
- In the lists of routes, an IPv6 peer or an unnumbered peer has an internal address in `240.0.0.0/4`.

### Policies

- BloodyBGP does not keep rejected routes. After a change of an import policy, it asks the peer to send the routes again.
- If the peer does not support Route Refresh, reset the session.

### Security

- The HTTP API does not have TLS.
- The TLS package for the gRPC API is a pre-alpha version.
- The gRPC API does not support TLS client certificates.
- TCP MD5 passwords and TTL security operate only on Linux.

### Large tables

- BloodyBGP puts routes with the same attributes into one UPDATE message. It sends a large table in parts, and it makes the next part only after the peer received the last one. Thus, a slow peer does not use much memory.
- If more than `max_tx_bytes` bytes wait for a peer, BloodyBGP resets the session. The default is 16 MiB.
- BloodyBGP compares a route with each prefix of a [prefix set](route-policies.md). A set with thousands of prefixes makes a policy slow.
- On Linux in a virtual machine, a peer received a table of 999,966 IPv4 routes in approximately 5 seconds. The daemon used a maximum of approximately 220 MB of memory.

### Software

- Blood 0.0.22 is a pre-alpha version. New versions can be incompatible.
- BloodyBGP does not save the routes that you add with an API. Add them again after a restart.

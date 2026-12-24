# Performance and limits

## Performance

The tables compare BloodyBGP with RustyBGP (`3492572`) and GoBGP (3.12.0) on an Apple M1 computer. The values are nanoseconds for each operation. A lower value is better.

| Operation | BloodyBGP | RustyBGP | GoBGP |
|---|---:|---:|---:|
| Decode an IPv4 UPDATE message | 160 | 286 | 1069 |
| Encode an IPv4 UPDATE message | 63 | 118 | 760 |
| Decode an IPv6 UPDATE message | 192 | 425 | 1302 |
| Encode an IPv6 UPDATE message | 62 | 133 | 854 |
| Decode an UPDATE message and add its route | 452 | 514 | 2759 |
| Add an IPv4 route | 72 | 176 | 727 |
| Add an IPv6 route | 50 | 195 | 741 |
| Add an IPv4 route with a policy | 65 | 326 | 933 |
| Remove an IPv4 route | 137 | 146 | 860 |
| Remove an IPv6 route | 54 | 144 | 930 |

RustyBGP removes IPv4 routes in 82 nanoseconds if all routes of a peer have the same attributes. It keeps such attributes only one time. BloodyBGP does this only for IPv6 routes. For IPv4, it keeps a copy for each route.

The value for "Remove an IPv6 route" is the average for two peers. BloodyBGP removes the routes of the last peer in one step. If you remove only one of the peers, the time can be two times as long.

> **Note:** These tests measure the libraries, not daemons with peers. Results on your computer can be different.

## Limits

### Network

- BloodyBGP installs routes in the kernel only on Linux, and only one path for each prefix. Refer to [System routes](system-routes.md#limits).
- If system routes are disabled, BloodyBGP does not examine if a next hop is reachable.
- There are no peer groups or dynamic peers.
- A peer cannot be a member of a [VRF](vrf.md#limits).
- IPv4 routes on an IPv6 session have the router ID as the next hop. If the peer cannot use it, set the next hop with an export policy.
- IPv6 routes on an IPv4 session have the IPv4 address in an IPv6 format (`::ffff:a.b.c.d`) as the next hop.
- In the lists of routes, an IPv6 peer has an internal address in `240.0.0.0/4`.

### Policies

- BloodyBGP does not keep rejected routes. After a change of an import policy, it asks the peer to send the routes again.
- If the peer does not support Route Refresh, reset the session.

### Security

- The HTTP API does not have TLS.
- The TLS package for the gRPC API is a pre-alpha version.
- The gRPC API does not support TLS client certificates.
- TCP MD5 passwords and TTL security operate only on Linux.

### Large tables

- BloodyBGP sends each prefix in a different UPDATE message.
- `max_prefixes` makes the daemon slower when the number of routes increases.

### Software

- Blood 0.0.22 is a pre-alpha version. New versions can be incompatible.
- BloodyBGP does not save the routes that you add with an API. Add them again after a restart.

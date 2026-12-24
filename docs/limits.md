# Performance and limits

## Performance

The tables compare BloodyBGP with RustyBGP (`3492572`) and GoBGP (3.12.0) on an Apple M1 computer. The values are nanoseconds for each operation. A lower value is better.

| Operation | BloodyBGP | RustyBGP | GoBGP |
|---|---:|---:|---:|
| Decode an IPv4 UPDATE message | 183 | 286 | 1079 |
| Encode an IPv4 UPDATE message | 64 | 119 | 757 |
| Decode an IPv6 UPDATE message | 228 | 423 | 1323 |
| Encode an IPv6 UPDATE message | 86 | 134 | 869 |
| Decode an UPDATE message and add its route | 480 | 522 | 2778 |
| Add an IPv4 route | 76 | 183 | 709 |
| Add an IPv6 route | 98 | 200 | 744 |
| Add an IPv4 route with a policy | 69 | 330 | 925 |
| Remove an IPv4 route | 141 | 149 | 871 |
| Remove an IPv6 route | 165 | 148 | 926 |

RustyBGP removes routes in 82 nanoseconds if all routes of a peer have the same attributes. It keeps such attributes only one time. BloodyBGP keeps a copy for each route.

> **Note:** These tests measure the libraries, not daemons with peers. Results on your computer can be different.

## Limits

### Network

- BloodyBGP does not install routes in the operating system. It does not forward traffic.
- There are no VRFs, peer groups, or dynamic peers.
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

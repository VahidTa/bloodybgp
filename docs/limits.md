# Performance and limits

## Performance

The tables compare BloodyBGP with RustyBGP (`3492572`) and GoBGP (3.12.0) on an Apple M1 computer. The values are nanoseconds for each operation. A lower value is better.

| Operation | BloodyBGP | RustyBGP | GoBGP |
|---|---:|---:|---:|
| Decode an IPv4 UPDATE message | 161 | 285 | 1074 |
| Encode an IPv4 UPDATE message | 64 | 118 | 755 |
| Decode an IPv6 UPDATE message | 193 | 428 | 1308 |
| Encode an IPv6 UPDATE message | 63 | 133 | 859 |
| Decode an UPDATE message and add its route | 377 | 514 | 2836 |
| Add an IPv4 route | 58 | 177 | 720 |
| Add an IPv6 route | 63 | 194 | 750 |
| Add an IPv4 route with a policy | 64 | 326 | 950 |
| Remove an IPv4 route | 52 | 144 | 894 |
| Remove an IPv6 route | 53 | 141 | 937 |

RustyBGP removes routes in approximately 81 nanoseconds if all routes of a peer have the same attributes. It keeps such attributes only one time. BloodyBGP does the same for the routes of one UPDATE message, and then removes a route in approximately 8 nanoseconds.

The values for "Remove" are the average for two peers. BloodyBGP removes the routes of the last peer in one step. If you remove only one of two IPv4 peers, the time for each route is approximately 54 nanoseconds. With 50 routes in each UPDATE message, it is approximately 14 nanoseconds.

On Linux, the daemon uses approximately 70 MB of memory for 200,000 IPv4 routes, if each UPDATE message has 900 routes. Routes with different attributes use more memory.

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

### Software

- Blood 0.0.22 is a pre-alpha version. New versions can be incompatible.
- BloodyBGP does not save the routes that you add with an API. Add them again after a restart.

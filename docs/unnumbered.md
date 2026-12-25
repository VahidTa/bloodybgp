# Unnumbered peers

An unnumbered peer has no address in the configuration. You give only the interface. BloodyBGP finds the IPv6 link-local address of the other router and uses it for the session. The link does not need IPv4 addresses or global IPv6 addresses.

> **Note:** Unnumbered peers operate only on Linux.

## Before you start

- The link must connect only two routers.
- IPv6 must be enabled on the interface. The interface must have a link-local address (`fe80::`).
- BloodyBGP must listen on an IPv6 address. For all addresses, set `listen_addr` to `::`.

## Add an unnumbered peer

1. Add the peer with the name of the interface:

   ```sh
   bldctl neighbor add interface eth0 as 65002 --active
   ```

   In the configuration file:

   ```json
   { "interface": "eth0", "remote_as": 65002, "passive": false }
   ```

2. Do the same on the other router.
3. Make sure that the session becomes `established`:

   ```sh
   bldctl neighbor eth0
   ```

The AS number is optional. Without it, BloodyBGP accepts all AS numbers.

A minimum of one router must start the connection. For this function, set `passive` to `false`.

The commands accept the name of the interface as the name of the peer. After BloodyBGP finds the router, the lists show the address and the interface, for example `fe80::2%eth0`.

## How BloodyBGP finds the router

BloodyBGP reads the IPv6 neighbor table of the kernel. It does not send Router Advertisements.

While there is no session, BloodyBGP sends an ICMPv6 echo request to all nodes on the link (`ff02::1`) each 2 seconds. The other router must find the address of BloodyBGP before it can send an answer. Thus, each router gets an entry in the neighbor table of the other router (RFC 4861).

The search continues until there is a session. Thus, you can start the routers in any sequence. If the address of the other router changes, BloodyBGP uses the new address after the session stops.

If there is a session, BloodyBGP keeps the address. If the interface is removed, the session stops.

## IPv4 routes with an IPv6 next hop

A link without IPv4 addresses needs IPv6 next hops for the IPv4 routes (RFC 8950). BloodyBGP offers this function to each peer with an IPv6 address and to each unnumbered peer. To set it to off for a peer with an IPv6 address, use this command:

```sh
bldctl neighbor update 2001:db8::2 --no-extended-next-hop
```

You cannot set it to off for an unnumbered peer. For a peer with an IPv4 address, the default is off. To set it to on, use `--extended-next-hop`.

The two routers must offer the function. These rules apply:

- On an IPv6 session, the own next hop for an IPv4 route is the IPv6 address of the session (RFC 8950, section 5).
- On an IPv4 session, the own next hop stays the IPv4 address of the session.
- BloodyBGP does not send a route with an IPv6 next hop to a peer that does not offer the function.
- An unnumbered peer that does not offer the function gets no IPv4 routes.

If a peer with an IPv6 address does not offer the function, BloodyBGP must use an IPv4 address as its own next hop. It uses the first address in this list that is available:

1. An IPv4 address of the interface of the session.
2. The router ID. This applies only to an internal peer or a multihop peer, and only if the router ID is an address of this computer.

If there is no such address, BloodyBGP does not send the IPv4 routes that need its own address. It writes the cause in the log. RFC 4271, section 6.3, does not permit other addresses for a directly connected external peer. An export policy can set a different next hop with the action [`next_hop`](route-policies.md#actions).

> **Note:** BloodyBGP reads the addresses of the interface when the session starts, and only on Linux. After a change of these addresses, reset the session.

You can also add an IPv4 route with a global IPv6 next hop:

```sh
bldctl global rib add 10.9.0.0/16 nexthop 2001:db8::77
```

With [system routes](system-routes.md), the kernel gets the interface together with the next hop:

```text
10.2.0.0/16 via inet6 fe80::2 dev eth0 proto bgp metric 20
```

A link-local address is correct only on its own link. For a peer on a different link, BloodyBGP replaces it with the global address of the next hop. If there is no global address, BloodyBGP uses its own address.

## Find the cause of a problem

`bldctl neighbor eth0` shows the cause in `Last error`:

| Text | Procedure |
|---|---|
| `there is no interface eth0` | Correct the name of the interface |
| `interface eth0 is down` | Enable the interface, and examine the cable |
| `interface eth0 has no link-local address` | Enable IPv6 on the interface |
| `no neighbor found on eth0 yet` | Make sure that the other router is on and has IPv6 on the link |
| `2 neighbors on eth0; only a link with two routers can be used` | Disconnect the other devices from the link |

> **Note:** The kernel can keep the address of a disconnected device for approximately 1 minute. Then BloodyBGP continues.

## Limits

- BloodyBGP needs the permission `CAP_NET_RAW`, or a group in `net.ipv4.ping_group_range`, to send echo requests. Without them, it waits until the other router sends data.
- You cannot use `multihop_ttl` or `route_server_client` with an unnumbered peer.
- If two peers have the same link-local address on different interfaces, use the same `auth_password` for the two peers. Linux cannot keep a different password for each interface.
- IPv6 next hops operate only for IPv4 unicast, not for the VPN families.
- A session to a global IPv6 address sends only the global next hop, not the link-local address.

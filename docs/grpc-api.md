# gRPC API

BloodyBGP supplies the gRPC API of GoBGP v4 (`api.GoBgpService`, version 4.12.0). RustyBGP supplies the same API. You can use the `gobgp` v4 command and clients that you made from the GoBGP v4 `.proto` files.

> **Note:** GoBGP v3 clients are not compatible. They receive `UNIMPLEMENTED`.

## Start

The API is enabled by default at `127.0.0.1:50051`.

```sh
sudo ./bloodybgp
gobgp global
gobgp neighbor add 10.0.0.2 as 65002
gobgp global rib add 192.0.2.0/24 nexthop 10.0.0.1 community 65001:100
gobgp global rib add -a ipv6 2001:db8:1::/48 nexthop 2001:db8::1
gobgp global rib add -a evpn macadv aa:bb:cc:dd:ee:ff 192.0.2.5 etag 100 label 200 rd 65001:200 rt 65001:200 encap vxlan
gobgp monitor global rib
```

- To change the address or the port, refer to [Settings](configuration.md).
- To set a token or TLS, refer to [API security](api-security.md).

The `gobgp` command cannot send a token. If the daemon has a token, use a different client.

BloodyBGP does not support server reflection. Thus, `grpcurl` must have the `.proto` files from `src/grpc/proto`.

## Supported calls

The API has 59 calls. BloodyBGP supports 18 calls fully and 31 calls with limits. The other 10 calls give `UNIMPLEMENTED`.

If a request has a field that BloodyBGP cannot use, BloodyBGP refuses the request. The error gives the name of the field. There are two exceptions: `afi_safis[].config.enabled` and the `family` of `ListRpki` have no effect.

### Daemon and peers

| Call | Support | Notes |
|---|---|---|
| `GetBgp` | full | |
| `StartBgp` | limits | Always `FAILED_PRECONDITION`. BGP operates while the daemon operates |
| `StopBgp` | none | Stop the daemon with `SIGTERM` |
| `AddPeer` | limits | Refer to [Peers](#peers) |
| `UpdatePeer` | limits | Refer to [Peers](#peers) |
| `DeletePeer` | full | |
| `ListPeer` | limits | The message counters are totals. There is no local address |
| `ResetPeer` | limits | Hard, or soft for import, export, or both. No `communication` |
| `ShutdownPeer` | limits | The session starts again after the connect-retry time. No `communication` |
| `EnablePeer` | full | |
| `DisablePeer` | limits | The peer stays disabled until `EnablePeer`. No `communication` |
| `WatchEvent` | limits | Refer to [Events](#events) |
| `AddPeerGroup`, `UpdatePeerGroup` | limits | Refer to [Peer groups](#peer-groups) |
| `DeletePeerGroup`, `ListPeerGroup` | full | |
| `AddDynamicNeighbor`, `ListDynamicNeighbor`, `DeleteDynamicNeighbor` | full | Refer to [Dynamic neighbors](peer-groups.md#dynamic-neighbors) |

### Routes

| Call | Support | Notes |
|---|---|---|
| `AddPath` | limits | All eight address families in the global table. Three families in a [VRF](#vrfs) |
| `AddPathStream` | limits | BloodyBGP applies each message when it arrives |
| `DeletePath` | limits | By route, by UUID, all routes of a family, or all routes. In the global table or in a VRF |
| `ListPath` | limits | Global, adj-in, adj-out, and VRF. Exact, longer, shorter, and longest match |
| `GetTable` | limits | Global, adj-in, adj-out, and VRF |
| `AddVrf` | limits | Refer to [VRFs](#vrfs) |
| `DeleteVrf`, `ListVrf` | full | |

### Policies

| Call | Support | Notes |
|---|---|---|
| `AddPolicy`, `DeletePolicy`, `SetPolicies` | limits | Refer to [Policies](#policies-1) |
| `ListPolicy` | limits | It fails if the API cannot describe one of the policies |
| `AddDefinedSet`, `DeleteDefinedSet`, `ListDefinedSet` | limits | No tag sets or next-hop sets |
| `AddStatement`, `DeleteStatement`, `ListStatement` | limits | Refer to [Policies](#policies-1) |
| `AddPolicyAssignment`, `DeletePolicyAssignment`, `ListPolicyAssignment`, `SetPolicyAssignment` | full | Global, or for one peer |

### RPKI, BMP, and other functions

| Call | Support | Notes |
|---|---|---|
| `AddRpki` | limits | No `lifetime` |
| `DeleteRpki`, `ResetRpki` | full | |
| `ListRpki`, `ListRpkiTable` | limits | The number of records is the total of all caches |
| `EnableRpki`, `DisableRpki` | none | Add or remove the cache |
| `AddBmp` | limits | The policy is `PRE`, `POST`, or `BOTH`. No statistics, `sys_name`, or `sys_descr` |
| `DeleteBmp`, `ListBmp` | full | |
| `EnableZebra` | limits | Enables the [system routes](system-routes.md). Only `route_types` applies, as in RustyBGP |
| `EnableMrt`, `DisableMrt` | none | |
| `SetLogLevel` | none | |
| `AddTcpAoKeychain`, `UpdateTcpAoKeychain`, `DeleteTcpAoKeychain`, `ListTcpAoKeychain` | none | |

> **Caution:** In `ResetPeer`, `ShutdownPeer`, `EnablePeer`, and `DisablePeer`, an empty address means all peers. `DeletePath` without a route, a UUID, or a family removes all local routes. GoBGP does the same.

## Peers

`AddPeer` and `UpdatePeer` accept these settings:

- address or interface, AS number, peer group, description, password, and port (default 179)
- passive mode and timers
- address families
- multihop and TTL security
- [BFD](bfd.md)
- route reflector client or [route server client](route-server.md)
- Graceful Restart, with `notification_enabled` and `longlived_enabled`
- ADD-PATH for the unicast families
- policies

BloodyBGP does not support TCP-AO, a local AS number for each peer, or the removal of private AS numbers. You cannot set a local address, a local port, or a prefix limit through this API.

For an [unnumbered peer](unnumbered.md), set `neighbor_interface`. `peer_asn` is then optional. The requests for one peer accept the name of the interface as the address. `ListPeer` shows the address that BloodyBGP found, for example `fe80::2%eth0`.

If the API cannot express a setting of a peer, `UpdatePeer` keeps that setting.

For [Long-Lived Graceful Restart](graceful-restart.md#long-lived-graceful-restart), set `longlived_enabled`, and enable `long_lived_graceful_restart` for each address family that uses it. If the families have different times, BloodyBGP refuses the request. It also refuses `stale_routes_time`. Use `gr_stale_time` in the configuration file.

### Peer groups

A [peer group](peer-groups.md) accepts the same settings as a peer. There is one exception: you cannot set `connect_retry`.

- A value of zero in `AddPeer` or `UpdatePeer` means that the peer has no value. The value of the group then applies.
- Thus, a client cannot set zero or `false` against the value of the group. For this, use the configuration file, `bldctl`, or the HTTP API.
- `UpdatePeerGroup` and `UpdatePeer` replace all settings that the API can express. A password and a list of families stay if the request does not have them.
- `UpdatePeerGroup` also changes the dynamic neighbors of the group.
- `UpdatePeer` refuses a dynamic neighbor.
- `DeletePeerGroup` refuses a group that is in use with `FAILED_PRECONDITION`.

### BFD

The intervals in `bfd` are microseconds. An interval must be a multiple of 1000, because BloodyBGP uses milliseconds. The value 0 is the default (1 second, multiplier 3). `port` must be 0 or the port of the RFC: 3784, or 4784 with `multihop`. Other values get the error `UNIMPLEMENTED`.

`ListPeer` shows the session in `state.bfd_state`. The times are nanoseconds after 1970-01-01.

### Passwords

`auth_password` sets the TCP MD5 password. It has 1 to 80 bytes. On macOS, BloodyBGP refuses it with `UNIMPLEMENTED`.

- The API never shows the password. In `ListPeer`, the field is always empty.
- An empty `auth_password` in `UpdatePeer` keeps the current password.
- A new password resets the session.
- To remove a password, use `bldctl neighbor update <ip> --no-password`.

The `gobgp` command does not have an option for a password.

> **Caution:** Without TLS, other persons on the network can read the password.

### Address families of a peer

IPv4 unicast and IPv6 unicast are always enabled. `afi_safis` adds the other families.

| `afi_safis` | Result |
|---|---|
| It has a minimum of one other family | BloodyBGP enables that family and the two unicast families |
| It has only the two unicast families | `UpdatePeer` removes the other families |
| It has only one unicast family | BloodyBGP refuses the request |
| It is empty | `UpdatePeer` keeps the families |

## Routes

| Family | Name in `gobgp` | Message |
|---|---|---|
| IPv4, IPv6 unicast | `ipv4`, `ipv6` | `IPAddressPrefix` |
| VPNv4, VPNv6 | `vpnv4`, `vpnv6` | `LabeledVPNIPAddressPrefix` with one label |
| EVPN | `evpn` | Route types 1 to 5 |
| IPv4, IPv6 flowspec | `ipv4-flowspec`, `ipv6-flowspec` | `FlowSpecNLRI` |
| BGP-LS | `ls` | `LsAddrPrefix` with a node, a link, or a prefix |

### Binary fields

You can use binary fields and typed fields. If a request has the two types, BloodyBGP uses `nlri_binary` and `pattrs_binary`.

To receive binary fields, set `enable_nlri_binary`, `enable_attribute_binary`, or `enable_only_binary`. If a typed message cannot describe a route fully, the answer always has the binary field also.

### Attributes

These attributes go through the API only as `UnknownAttribute` with their binary value:

| Attribute | Type |
|---|---|
| `TUNNEL_ENCAP` | 23 |
| IPv6 extended communities | 25 |
| `BGP-LS` | 29 |
| `PREFIX_SID` | 40 |

Thus, `gobgp` shows them as bytes. It cannot add a BGP-LS attribute such as `node-name`. For this, use [`bldctl`](address-families.md#bgp-ls).

You cannot add these attributes:

- For unicast routes: confederation segments in the AS path, AGGREGATOR, ATOMIC_AGGREGATE, and unknown attributes.
- For all families: AIGP, ORIGINATOR_ID, and CLUSTER_LIST.

### Special rules

- **Next hop:** The IPv4 next hop `0.0.0.0` means the router ID. An IPv6 route must have a next hop.
- **EVPN multicast:** The route must have a `PmsiTunnelAttribute` (RFC 7432).
- **EVPN Ethernet segment:** For an ESI of type 1, 2, or 3, BloodyBGP adds the ES-Import route target, as GoBGP does.
- **EVPN MAC mobility:** If a different router advertises the same MAC address, BloodyBGP adds the subsequent sequence number. It refuses a lower number.
- **Flowspec:** A route has no next hop. BloodyBGP ignores a next hop in the request.
- **Flowspec validation:** A rule that fails the validation has the mark `filtered`. It is never the best route.

### VRFs

- `AddVrf` refuses a name or an `id` that a different VRF has. Refer to [VRFs](vrf.md) for the permitted values.
- To add or remove a route in a VRF, set `vrf_id` to its name. IPv4 and IPv6 unicast routes and EVPN routes of the types 2 and 3 are permitted.
- `DeletePath` with only a VRF removes the routes that you added to this VRF.
- `ListPath` with the table type `VRF` and the name of the VRF shows all routes that the VRF accepts. A prefix has one entry for each route distinguisher. The IPv4 and IPv6 routes have no route distinguisher, label, or extended communities.
- `best` shows the one route that the VRF selected for a prefix.
- To add a peer to a VRF, set `vrf` in `conf`. `replace_peer_asn` is the setting [`as_override`](vrf.md#sites-with-the-same-as-number). The full name of the peer is `<ip>@<vrf>`.
- The API cannot express the Site of Origin. `UpdatePeer` keeps it.
- `DeleteVrf` refuses a VRF that has peers with `FAILED_PRECONDITION`.

### Filters

| Family | Filter for `ListPath` |
|---|---|
| Unicast | Prefix |
| VPN | Prefix, with an optional `rd` |
| EVPN | `a-d`, `macadv`, `multicast`, `esi`, or `prefix` |
| Flowspec, BGP-LS | No filter |

The adj-in table shows only accepted routes. Thus, `received` is equal to `accepted`.

BloodyBGP reads a table in small parts so that BGP can continue. Thus, routes can change while you read the table.

## Policies

- A community set has exact values. Regular expressions are not permitted.
- An AS path set can have `^N_`, `_N$`, `^N$`, and `_N_`.
- A neighbor condition has one IPv4 address.
- A policy of a peer replaces the global policy.
- You can list, assign, and remove a policy that comes from the configuration file or the HTTP API. You cannot change it through gRPC.
- `SetPolicies` replaces all policies, sets, and assignments. A peer that is not in the request has no policy of its own. If the peer is a member of a peer group, it uses the policies of the group.
- If a different interface removes a prefix set, BloodyBGP also removes the statements that use it, but only if no policy uses these statements.
- If `afi_safi_in` has some families, but not all eight, BloodyBGP makes one statement for each family.

## Events

`WatchEvent` can send these events:

- a change of the state of a peer
- a new best route
- a received route, before or after the policy
- End-of-RIB

`init` operates only for best routes and for routes after the policy.

To receive only the routes of one peer, set `peer_address` in the filter. For a peer in a VRF, use its full name `<ip>@<vrf>`.

- BloodyBGP can send the same best route again.
- A withdrawal has no attributes.
- When you remove a peer, there is no event.
- If a client is too slow, BloodyBGP disconnects it with `RESOURCE_EXHAUSTED`.

## Maximum values

| Item | Maximum |
|---|---|
| Connections | 64 |
| Calls for each connection | 32 |
| Size of a message | 4 MiB |
| Unfinished requests, total | 32 MiB |
| Table lists at the same time | 8 |
| `WatchEvent` calls at the same time | 64 |
| Data that waits for each `WatchEvent` call | 8 MiB |

> **Note:** For many EVPN MAC routes, put more than one route in each `AddPathStream` message. BloodyBGP examines the EVPN table one time for each message.

## Differences from GoBGP

BloodyBGP obeys the RFCs first, then GoBGP v4.12.0, then RustyBGP.

### Security

| Subject | GoBGP | BloodyBGP | Cause |
|---|---|---|---|
| Authentication | TLS client certificates | Token (RFC 6750). Necessary if the API is not local | Security |
| Password in `ListPeer` | Shown | Not shown | Security |
| `UpdatePeer` without a password | Removes the password | Keeps the password | The list does not show the password. Thus, a client cannot send it back |
| TLS | Older versions also permitted | Only TLS 1.3 with ALPN `h2` | RFC 8446, RFC 9113 |

### Requests

| Subject | GoBGP | BloodyBGP | Cause |
|---|---|---|---|
| Fields without a function | Frequently ignored | Refused | A client must know that a setting has no effect |
| Error codes | Frequently `UNKNOWN` | Specific codes, as in RustyBGP | Clients can use them |
| Peer without `afi_safis` | Only the family of the peer address | The two unicast families | BloodyBGP always uses the two families |
| Empty `afi_safis` in `UpdatePeer` | Default family | Keeps the families | Prevents an accidental change |
| TTL of more than 255 | Value is cut | `INVALID_ARGUMENT` | A TTL has one octet |
| `UpdatePeerGroup` with dynamic neighbors | They keep the old settings | They get the new settings | One group has one set of settings |
| Peer without an AS number, also not in its group | Accepts all AS numbers | Refused. Only [dynamic neighbors](peer-groups.md#accept-all-as-numbers) can have all AS numbers | BloodyBGP must know if it connects to an internal or an external peer |
| `StartBgp`, `StopBgp` | Start and stop BGP | Not available | BGP operates with the daemon |
| Soft reset for import | Uses stored routes | Sends Route Refresh (RFC 2918) | BloodyBGP [keeps the received routes](route-policies.md#received-routes) only for some peers |
| `enable_filtered` | Shows rejected routes | Refused | Same cause |
| `communication` | Sent to the peer (RFC 9003) | Refused | Not supported |
| `peer_address` for best routes and End-of-RIB events | Ignored | Used | Fewer unwanted events |
| `init` for adj-in and End-of-RIB | Supported | Refused | BloodyBGP [keeps the received routes](route-policies.md#received-routes) only for some peers |
| Slow `WatchEvent` client | Events wait without a limit | Disconnected | Memory |

### Routes and policies

| Subject | GoBGP | BloodyBGP | Cause |
|---|---|---|---|
| `DeletePath` with a VRF and without a route | Removes all local routes | Removes only the routes of the VRF | Safety. RustyBGP does the same |
| `ListPath` with a VRF and `prefixes` | The filter is ignored | The filter is used | RustyBGP does the same |
| `source_asn`, `source_id`, `neighbor_ip`, `identifier`, `no_implicit_withdraw` | Used or ignored | Refused | A local route always comes from the daemon |
| Different families in one request | Not always examined | `INVALID_ARGUMENT` | The request is not clear |
| Route that is too large for one UPDATE message | Accepted | Refused | BGP cannot send it (RFC 4271) |
| First MAC mobility number | 0 | 1 | RFC 7432: no number is equal to 0 |
| MAC route on the same Ethernet segment as a different router | Number increases | Number stays the same | RFC 7432: the MAC address did not move |
| EVPN multicast route without a PMSI Tunnel | Accepted | Refused | RFC 7432 |
| VPN route with more than one label | Accepted | Refused | RFC 8277: the capability is necessary |
| Typed messages for the attributes 23, 25, 29, and 40 | Supported | Only binary | Not supported |
| `local_pref_eq` or `med_eq` with the value 0 | Ignored | Agrees with 0 | The request has the value |
| `ListPolicyAssignment` | All peers | Peers with their own policy | The other peers use the global policy |
| `AddBmp` with `LOCAL` or `ALL` | Supported | Refused | Not supported |
| `statistics_timeout`, `sys_name`, and `sys_descr` in `AddBmp`, `lifetime` in `AddRpki` | Used | Refused | Not supported |

## Source files

The `.proto` files in `src/grpc/proto` come from GoBGP v4.12.0 and keep their license. A program makes the files in `src/grpc/gen` from them. The command is at the start of `src/grpc/service.blood`.

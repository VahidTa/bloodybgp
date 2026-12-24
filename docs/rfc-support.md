# RFC support

BloodyBGP obeys the RFCs first. If an RFC permits more than one solution, BloodyBGP does the same as GoBGP and RustyBGP.

## Supported RFCs

| RFC | Subject | Limits |
|---|---|---|
| 4271 | BGP-4 | No route aggregation. Reachable next hops only with [system routes](system-routes.md#next-hops) |
| 4760, 2545 | Multiprotocol BGP, IPv6 | |
| 5492 | Capabilities | |
| 6793 | AS numbers with 4 octets | |
| 6286 | Unique router IDs in an AS | |
| 7606, 7607 | Errors in UPDATE messages, AS 0 | |
| 4486, 6608 | Subcodes of NOTIFICATION messages | |
| 2918 | Route Refresh | |
| 4456 | Route reflection | |
| 7911 | ADD-PATH | Only IPv4 unicast and IPv6 unicast |
| 4724 | Graceful Restart | |
| 1997, 4360, 5668, 5701, 7153, 8092 | Communities | |
| 8212 | Policies for external peers | Disabled by default |
| 6811 | RPKI origin validation | Only IPv4 unicast and IPv6 unicast |
| 8210, 6810 | RPKI to Router protocol | Only TCP without encryption |
| 7854 | BMP | No statistics messages |
| 2385 | TCP MD5 passwords | Only Linux |
| 5082 | TTL security | Only Linux |
| 4364, 4659, 8277 | L3VPN, [VRFs](vrf.md) | One label for each route. No peers in a VRF |
| 3032 | MPLS labels in the kernel | Only Linux, for VRFs |
| 7432, 9136 | EVPN | Route types 1 to 5. No MAC-VRFs |
| 8955, 8956, 9117 | Flowspec | The rules are not installed |
| 9552 | BGP-LS | Only the exchange of routes |
| 8669, 9252, 6514 | Prefix-SID, SRv6 services, PMSI Tunnel | Only examined and sent again |
| 6750 | Tokens for the APIs | |

## RFCs without support

| RFC | Subject |
|---|---|
| 5925 | TCP-AO |
| 5065 | AS confederations |
| 5880 | BFD |
| 4684 | Route target constraint |
| 7313 | Enhanced Route Refresh |
| 8538 | Graceful Restart after a NOTIFICATION message |
| 9494 | Long-Lived Graceful Restart |
| 8654 | BGP messages of more than 4096 octets |
| 8950 | IPv4 routes with an IPv6 next hop |
| 9003 | Text in a shutdown message |
| 9234 | BGP roles |
| 9251 | EVPN route types 6 to 8 |

## Differences from GoBGP and RustyBGP

This table gives the primary differences. The pages for the [gRPC API](grpc-api.md#differences-from-gobgp) and the [address families](address-families.md#differences-from-gobgp-and-rustybgp) give more differences.

| Subject | GoBGP and RustyBGP | BloodyBGP | Cause |
|---|---|---|---|
| BGP port | 179 | 1790 | Port 179 usually needs administrator permissions |
| API without a token | Permitted on all addresses | Permitted only on the local computer | Security |
| Password in the API | GoBGP shows it | Not shown | Security |
| Flowspec rules | Not compared with unicast routes | Compared by default | RFC 8955 and RFC 9117 |
| Second connection of a peer with Graceful Restart | The new connection closes | The old connection closes after a correct OPEN message | RFC 4724 |
| Next hop of VPN and EVPN routes to an external peer | Own address | Not changed by default | BloodyBGP is usually a route reflector for these routes |

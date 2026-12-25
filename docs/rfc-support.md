# RFC differences

BloodyBGP obeys the RFCs first. If an RFC permits more than one solution, BloodyBGP does the same as GoBGP and RustyBGP.

For the RFCs that BloodyBGP obeys, refer to [Supported RFCs](supported-rfcs.md).

## RFCs without support

| RFC | Subject |
|---|---|
| 5925 | TCP-AO |
| 5065 | AS confederations |
| 4684 | Route target constraint |
| 6368 | Internal BGP between a provider and a customer in a VRF |
| 7313 | Enhanced Route Refresh |
| 8654 | BGP messages of more than 4096 octets |
| 9003 | Text in a shutdown message |
| 9234 | BGP roles |
| 9251 | EVPN route types 6 to 8 |

## Differences from GoBGP and RustyBGP

This table gives the primary differences. The pages for the [gRPC API](grpc-api.md#differences-from-gobgp) and the [address families](address-families.md#differences-from-gobgp-and-rustybgp) give more differences.

| Subject | GoBGP and RustyBGP | BloodyBGP | Cause |
|---|---|---|---|
| API without a token | Permitted on all addresses | Permitted only on the local computer | Security |
| Password in the API | GoBGP shows it | Not shown | Security |
| Number of dynamic neighbors | No limit | 100 by default | Security |
| Password of a prefix that the kernel refuses | GoBGP accepts connections without a signature | Connections are refused | Security |
| Flowspec rules | Not compared with unicast routes | Compared by default | RFC 8955 and RFC 9117 |
| Second reset of a peer before End-of-RIB, with RFC 8538 | GoBGP removes the old `stale` routes | The routes stay until `gr_stale_time` ends | RFC 8538, section 4.1 |
| Long-lived `stale` routes to a peer without this function | RustyBGP sends them | Not sent | RFC 9494, section 4.3 |
| Maximum for the time of long-lived `stale` routes | None. The value of the peer applies | `llgr_stale_time` is the maximum | RFC 9494, section 4.2 |
| Second connection of a peer with Graceful Restart | The new connection closes | The old connection closes after a correct OPEN message | RFC 4724 |
| Source of BFD packets | RustyBGP does not discard packets with a TTL below 255 | Discarded | RFC 5881 |
| Start of BFD | GoBGP starts BFD after BGP | At the same time as BGP | Some routers do not start BGP before BFD |
| Neighbor by interface | Examined one time, at the start | Examined until there is a session | The list of neighbors in the kernel is frequently empty after a start |
| More than two routers on a link of an unnumbered peer | GoBGP refuses the peer. RustyBGP uses the first router | The peer waits, and shows an error | BloodyBGP cannot know which router is correct |
| IPv4 routes with an IPv4 next hop on a session with RFC 8950 | RustyBGP sends them in `MP_REACH_NLRI` | Sent in the usual fields, as GoBGP does | RFC 8950 changes only routes with an IPv6 next hop |
| Next hop of VPN and EVPN routes to an external peer | Own address | Not changed by default | RFC 8277, section 3.2.2, and RFC 4364, section 10. Refer to [Next hop](address-families.md#next-hop) |

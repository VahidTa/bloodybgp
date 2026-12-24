# RFC differences

BloodyBGP obeys the RFCs first. If an RFC permits more than one solution, BloodyBGP does the same as GoBGP and RustyBGP.

For the RFCs that BloodyBGP obeys, refer to [Supported RFCs](supported-rfcs.md).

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

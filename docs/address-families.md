# Address families

IPv4 unicast and IPv6 unicast are always enabled. BloodyBGP can also exchange routes of six other address families.

| Name | Other names | AFI/SAFI | RFC |
|---|---|---|---|
| `l3vpn-ipv4-unicast` | `vpnv4`, `vpn-ipv4` | 1/128 | 4364 |
| `l3vpn-ipv6-unicast` | `vpnv6`, `vpn-ipv6` | 2/128 | 4659 |
| `l2vpn-evpn` | `evpn` | 25/70 | 7432, 9136 |
| `ipv4-flowspec` | `flowspec`, `flowspec4` | 1/133 | 8955, 9117 |
| `ipv6-flowspec` | `flowspec6` | 2/133 | 8956, 9117 |
| `ls` | `bgp-ls`, `bgpls` | 16388/71 | 9552 |

For these families, BloodyBGP is a route reflector or a controller. It receives, examines, keeps, selects, and sends routes. You can also add routes with an API.

> **Note:** BloodyBGP does not make bridges or firewall rules from these routes. L3VPN routes can go into [VRFs](vrf.md).

## Enable a family

A family operates only if the two routers enable it.

```sh
bldctl neighbor add 192.0.2.2 as 65001 --families l2vpn-evpn,ipv4-flowspec
```

For a peer that is in the configuration:

```sh
bldctl neighbor update 192.0.2.2 --families l2vpn-evpn,ipv4-flowspec
```

In the configuration file:

```json
{
  "peer_ip": "192.0.2.2",
  "remote_as": 65001,
  "rr_client": true,
  "families": ["l3vpn-ipv4-unicast", "l2vpn-evpn", "ipv4-flowspec"]
}
```

`bldctl neighbor <ip>` shows the families in the configuration and the families that the two routers use.

A change of the families resets the session. If you make the change with a configuration reload, it starts with the next session.

## Show, add, and remove routes

| Task | `bldctl` | HTTP API |
|---|---|---|
| Show the best routes | `global rib -a <family>` | `GET /rib?family=<family>` |
| Add a route | `global rib add -a <family> ...` | `POST /rib?family=<family>` |
| Remove a route that you added | `global rib del -a <family> ...` | `DELETE /rib?family=<family>` |
| Show the routes from a peer | `neighbor <ip> adj-in -a <family>` | `GET /peers/<ip>/adj-in?family=<family>` |
| Show the routes to a peer | `neighbor <ip> adj-out -a <family>` | `GET /peers/<ip>/adj-out?family=<family>` |

These words are applicable to all families: `nexthop`, `origin`, `local-pref`, `med`, `community`, `ext-community`, and `large-community`.

You can also give a route as hexadecimal digits with `hex <digits>`. In JSON, the field is `nlri_hex`.

## L3VPN

```sh
bldctl global rib add -a vpnv4 rd 65001:1 prefix 10.1.0.0/24 label 100 \
    nexthop 192.0.2.1 ext-community rt:65001:100
bldctl global rib del -a vpnv4 rd 65001:1 prefix 10.1.0.0/24
```

The same route with the HTTP API:

```sh
curl -X POST 'http://127.0.0.1:8080/rib?family=vpnv4' -H "Content-Type: application/json" -d '{
  "rd": "65001:1", "prefix": "10.1.0.0/24", "labels": [100],
  "next_hop": "192.0.2.1", "ext_communities": ["rt:65001:100"]}'
```

- The route distinguisher (RD) can be `65001:1`, `192.0.2.1:1`, or `4200000000:1`.
- A route has one label. BloodyBGP refuses more than one label.
- The RD and the prefix identify a route. The label does not.

## EVPN

```sh
bldctl global rib add -a evpn type mac-ip rd 65001:1 mac 00:11:22:33:44:55 ip 10.0.0.1 label 1000 \
    nexthop 192.0.2.1 ext-community rt:65001:300 ext-community encap:8
bldctl global rib add -a evpn type multicast rd 65001:1 ip 192.0.2.1 pmsi-label 1000 nexthop 192.0.2.1
bldctl global rib add -a evpn type ip-prefix rd 65001:1 prefix 10.5.0.0/16 gateway 10.0.0.1 nexthop 192.0.2.1
bldctl global rib add -a evpn type ethernet-segment rd 65001:1 esi 01:aa:bb:cc:dd:ee:ff:00:64:00 \
    ip 192.0.2.1 nexthop 192.0.2.1 ext-community es-import:aa:bb:cc:dd:ee:ff
```

| Type | Name |
|---|---|
| 1 | `ethernet-ad` |
| 2 | `mac-ip` |
| 3 | `multicast` |
| 4 | `ethernet-segment` |
| 5 | `ip-prefix` |

BloodyBGP discards received routes of other types. The session stays up.

- `label` is the full field of 24 bits. Thus, write a VNI as it is.
- `pmsi-label` adds a PMSI Tunnel attribute for ingress replication. A route of type 3 must have this attribute.
- Labels do not identify a route. For type 2, the ESI also does not. For type 5, the ESI and the gateway do not.

### MAC mobility

If two routers advertise the same MAC address, BloodyBGP compares the routes in this sequence:

1. A static MAC address is better (`mac-mobility:0:sticky`).
2. The higher sequence number is better. No number is equal to 0.
3. If the Ethernet segments are different, the lower next hop is better.
4. The usual steps follow. Refer to [Best route](concepts.md#best-route).

## Flowspec

```sh
bldctl global rib add -a ipv4-flowspec match destination 10.0.0.0/24 match protocol =6 \
    match destination-port '>=80&<=90 =443' then discard
bldctl global rib add -a ipv6-flowspec match destination 2001:db8::/32 match next-header =17 \
    then rate-bytes:65001:125000 then action:sample
```

### Conditions

- `destination`, `source`
- `protocol` (IPv4), `next-header` (IPv6)
- `port`, `destination-port`, `source-port`
- `icmp-type`, `icmp-code`
- `tcp-flags`, `packet-length`, `dscp`, `fragment`
- `flow-label` (IPv6)

| Value | Meaning |
|---|---|
| `=80` | Equal to 80 |
| `!=80` | Not equal to 80 |
| `>=80&<=90` | From 80 to 90 |
| `=80 =443` | 80 or 443 |
| `0x02` or `S` | For `tcp-flags` and `fragment`: a minimum of one of these bits |
| `=0x12` | For `tcp-flags` and `fragment`: exactly these bits |
| `::1234:5678:9a00:0/104/64` | An IPv6 prefix with an offset of 64 bits |

### Actions

| Action | Function |
|---|---|
| `discard` | Discard the packets |
| `rate-bytes:<as>:<rate>` | Maximum number of bytes each second |
| `rate-packets:<as>:<rate>` | Maximum number of packets each second |
| `action:sample` | Take samples of the packets |
| `action:terminal` | Set the terminal bit of the traffic action |
| `redirect:<as>:<number>` | Send the packets to a VRF |
| `mark:<dscp>` | Set the DSCP value |

`GET /rib` shows the rules in the sequence in which a router applies them (RFC 8955).

### Validation

A flowspec rule can stop traffic. Thus, BloodyBGP compares each rule from a peer with the unicast routes (RFC 8955, RFC 9117). It uses and sends a rule only if all these conditions are true:

- The rule has a destination prefix.
- The rule comes from the same router as the best unicast route for that prefix. As an alternative, it comes from an internal peer and has an empty AS path.
- For an external peer, the first AS number in the path is the same as in the best unicast route.
- No longer prefix in that destination comes from a different adjacent AS.

A rule that fails stays in `adj-in` with `"feasible": false`. BloodyBGP uses it when the unicast routes change and the rule becomes correct.

A controller frequently sends no unicast routes. For such a peer, disable the validation:

```sh
bldctl neighbor update 192.0.2.2 --no-flowspec-validation
```

> **Caution:** Do this only for a peer that you trust.

BloodyBGP does not examine the rules that you add with an API.

With more than 1024 unicast prefixes, the validation starts after a short time. This time is 200 milliseconds, and 1 millisecond more for each 1000 prefixes.

## BGP-LS

```sh
bldctl global rib add -a ls type node protocol isis-l2 local-node as=65001,ls-id=0,router=0000.0000.0001 \
    nexthop 192.0.2.1 attr node-name=r1
bldctl global rib add -a ls type link protocol ospfv2 local-node as=65001,area=0.0.0.0,router=1.1.1.1 \
    remote-node as=65001,area=0.0.0.0,router=2.2.2.2 interface 10.0.0.1 neighbor 10.0.0.2 \
    nexthop 192.0.2.1 attr igp-metric=10
bldctl global rib add -a ls type prefix-v4 protocol ospfv2 local-node as=65001,router=1.1.1.1 \
    prefix 10.77.0.0/18 nexthop 192.0.2.1
```

A route can be a `node`, a `link`, a `prefix-v4`, or a `prefix-v6`.

BloodyBGP keeps unknown TLVs and unknown route types without a change. To write an attribute without a name, use `NUMBER=0xHEX`.

BloodyBGP does not read routes from OSPF or IS-IS.

## Next hop

| Peer | Next hop |
|---|---|
| Internal | Not changed |
| External, L3VPN or EVPN | Not changed. To use the router ID, set `next_hop` to `self` |
| External, BGP-LS | The router ID. To keep the next hop, set `next_hop` to `unchanged` |
| All, flowspec | None |

A next hop from an export policy has priority. A route that you added keeps its next hop.

These RFCs apply to L3VPN and EVPN routes that go to an external peer:

- RFC 4271, section 5.1.3, recommends the own address as the default next hop.
- RFC 8277, section 3.2.2, is stricter for routes with a label. If a router changes the next hop, the route must have a label that is valid at the new next hop.
- RFC 4364, section 10, method (c), keeps the next hop between route reflectors of different AS numbers.

BloodyBGP does not make new labels for the routes of other routers. With its own address and the old label, the traffic would be lost. Thus, it keeps the next hop and the label, as in method (c). Method (b) of RFC 4364, with a new label at the AS border, is not available.

> **Caution:** Set `next_hop` to `self` for L3VPN or EVPN only if the router with this address accepts the labels in the routes. If it does not, the traffic is lost.

## Prefix-SID and SRv6

The Prefix-SID attribute stays in the AS by default (RFC 8669). BloodyBGP sends it to internal peers. It ignores the attribute from external peers.

Routes with SRv6 services do not operate without this attribute. If such routes must go to a different AS, set `prefix_sid` to `true` on the two routers.

## Policies

- These conditions are applicable: `neighbor`, `family`, AS path, communities, `origin`, `med`, and `local_pref`.
- A prefix set is compared with the prefix in an L3VPN route.
- A prefix set never agrees with an EVPN, flowspec, or BGP-LS route.
- The RPKI state of these routes is always `not-found`.

## Other behavior

- Loop prevention, route reflection, and communities operate as for unicast routes.
- BloodyBGP sends each route in a different UPDATE message.
- BloodyBGP does not send a route of more than 4096 octets. For BGP-LS, it first tries to send the route without its attribute.
- `max_prefixes` includes the routes of all families.
- [Graceful Restart](graceful-restart.md) and Route Refresh operate for each family.

## Errors in received routes

| Error | Result | RFC |
|---|---|---|
| An attribute is not correct, but BloodyBGP can read the routes | The routes are withdrawn | 7606 |
| An empty community attribute | The routes are withdrawn | 7606 |
| An empty CLUSTER_LIST | From an internal peer: the routes are withdrawn. From an external peer: the attribute is discarded | 7606 |
| A PMSI Tunnel with an unknown type or an incorrect identifier | The routes are withdrawn | 6514 |
| An SRv6 service in the Prefix-SID is not correct | The routes are withdrawn | 9252 |
| Other errors in the Prefix-SID | The attribute is discarded | 8669 |
| An EVPN route of an unknown type | That route is discarded | 7606 |
| An EVPN, flowspec, or BGP-LS route is not correct, but its length is | That route is discarded | 7606 |
| TLVs of a BGP-LS route are not in sequence | That route is discarded | 9552 |
| The BGP-LS attribute is not correct | The attribute is discarded | 9552 |
| An EVPN route of type 5 without a destination for the traffic | The route is withdrawn | 9136 |
| BloodyBGP cannot find the end of a route | The session is reset | 7606 |

## Limits

- There are no MAC-VRFs.
- BloodyBGP does not select a designated forwarder and does not find duplicate MAC addresses.
- VPN flowspec (SAFI 134) and L2VPN flowspec are not supported.
- Route target constraint (RFC 4684) is not supported. A peer receives all routes of its families.
- ADD-PATH operates only for unicast routes.
- An L3VPN route has a maximum of one label.
- EVPN route types 6 to 8 (RFC 9251) are not supported.
- Only IPv4 unicast routes can have an IPv6 next hop (RFC 8950). BloodyBGP does not send an L3VPN route with an IPv4 prefix if a policy gives it an IPv6 next hop.

## Differences from GoBGP and RustyBGP

| Subject | GoBGP and RustyBGP | BloodyBGP | Cause |
|---|---|---|---|
| L3VPN labels | A stack of labels is permitted | One label | RFC 8277: a stack needs a capability that no router offers |
| Next hop to an external peer (L3VPN, EVPN) | Own address, with the label of the other router | Not changed | RFC 8277. Refer to [Next hop](#next-hop) |
| `self` | Local address of the session | Router ID | Not dependent on the session |
| Prefix-SID to an external peer | Sent | Not sent by default | RFC 8669 |
| MAC mobility | GoBGP uses it only for its own routes. RustyBGP uses it for the best route | Used for the best route, with all rules of the RFC | RFC 7432 |
| Flowspec validation | None | Enabled by default | RFC 8955, RFC 9117 |
| Prefix set for L3VPN routes | GoBGP: compared. RustyBGP: never agrees | Compared, as in GoBGP | No RFC is applicable |
| Second connection of a peer with Graceful Restart | The new connection closes | The old connection closes after a correct OPEN message | RFC 4724 |
| Forwarding State bit | GoBGP: set after a start with `-r`. RustyBGP: never set | Set after a start with `-r`, and for each new session of a daemon that continued to operate | RFC 4724: the tables were kept |
| PMSI Tunnel | GoBGP examines only the length | Type and identifier are examined | RFC 6514 |
| EVPN type 3 without a PMSI Tunnel | GoBGP permits it | Refused | RFC 7432 |

## Use with GoBGP 3.12.0

BloodyBGP was tested with GoBGP 3.12.0. That version has these errors:

- If you add a BGP-LS route with its API, the TLVs are not in the correct sequence. BloodyBGP discards such a route.
- It cannot read or write flowspec rules of 240 octets or more.
- `gobgp global rib -a ls` stops if the table contains a BGP-LS prefix that is longer than 8 bits.

# VRFs

A VRF is a routing table for one customer. Different VRFs can use the same IP addresses. The routes of the VRFs go between the routers as L3VPN routes (RFC 4364, RFC 4659).

A VRF has these fields:

| Field | Necessary | Function |
|---|---|---|
| `name` | yes | 1 to 15 bytes. Spaces, `/`, and `:` are not permitted |
| `rd` | yes | Route distinguisher (RD). It goes in front of each prefix that the VRF sends |
| `import_rt` | no | Route targets. The VRF accepts a route that has a minimum of one of them |
| `export_rt` | no | Route targets. BloodyBGP adds them to each route that the VRF sends |
| `id` | no | Number of a Linux routing table. The default is `0`, no table. Refer to [System routes](system-routes.md#vrfs) |

- An RD can be `65001:1`, `192.0.2.1:1`, or `4200000000:1`. A route target has the same format.
- Two VRFs cannot have the same name, or the same `id` other than `0`.
- Linux uses the tables 253, 254, and 255. Thus, you cannot use these numbers as `id`.
- BloodyBGP gives each VRF an MPLS label from 16 to 1048575. A label is free again when you remove its VRF.

> **Note:** Give each VRF a different RD. Two VRFs with the same RD cannot add the same prefix.

## Add a VRF

1. Enable the VPN families for the peer. Refer to [Address families](address-families.md#enable-a-family).
2. Add the VRF:

   ```sh
   bldctl vrf add red rd 65001:1 rt both 65001:100
   ```

3. Show the VRFs:

   ```sh
   bldctl vrf
   ```

After `rt`, write `import`, `export`, or `both`, and then one or more route targets. You can write more than one group:

```sh
bldctl vrf add blue id 200 rd 65001:2 rt import 65001:100 65001:200 export 65001:200
```

In the configuration file:

```json
{ "vrfs": [
  { "name": "red", "rd": "65001:1", "import_rt": ["65001:100"], "export_rt": ["65001:100"] }
] }
```

After a reload, a VRF keeps its label and its routes if only `import_rt` is different. If a different field changed, BloodyBGP removes the VRF and adds it again. Then you must add its routes again.

## Add and remove routes

```sh
bldctl vrf red rib add 10.1.0.0/16 nexthop 192.0.2.1 community 65001:7
bldctl vrf red rib add 2001:db8:1::/48
bldctl vrf red rib del 10.1.0.0/16
```

BloodyBGP sends such a route to the peers as an L3VPN route. The route has the RD, the label, and the export route targets of the VRF. If you do not give a next hop, BloodyBGP uses the router ID.

You can also add EVPN routes of the types `mac-ip` and `multicast`. They get the RD and the export route targets of the VRF, but not its label:

```sh
bldctl vrf red rib add -a evpn type mac-ip mac 00:11:22:33:44:55 ip 10.0.0.1 label 1000 nexthop 192.0.2.1
```

With the HTTP API, add the field `vrf` to the route:

```sh
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"vrf":"red","prefix":"10.1.0.0/16","next_hop":"192.0.2.1"}'
```

The next hop `0.0.0.0` means the router ID.

## Show the routes

```sh
bldctl vrf red rib
```

The list has the best route of each prefix. A VRF gets these routes:

- the L3VPN routes that have one of its import route targets
- the routes that you added to this VRF, with all route targets

Many routers can send the same prefix, each with a different RD. BloodyBGP compares the routes of all RDs and selects one. If this route goes away, BloodyBGP immediately selects the subsequent one.

EVPN routes do not go into this list. To show them, use `bldctl global rib -a evpn`.

## Remove a VRF

```sh
bldctl vrf del red
```

BloodyBGP also withdraws the routes that you added to this VRF. The routes from the peers stay in the VPN tables.

## Use the gRPC API

The commands of `gobgp` v4 for VRFs operate with BloodyBGP:

```sh
gobgp vrf add red rd 65001:1 rt both 65001:100
gobgp vrf red rib add 10.1.0.0/16 nexthop 192.0.2.1
gobgp vrf red rib
gobgp vrf del red
```

Refer to [gRPC API](grpc-api.md#vrfs) for the calls.

## Limits

- A peer cannot be a member of a VRF. Its unicast routes always go into the global table.
- BloodyBGP does not copy routes between the global table and a VRF.
- Flowspec routes in a VRF (SAFI 134) are not supported.
- Route target constraint (RFC 4684) is not supported. A peer receives the L3VPN routes of all VRFs.
- Only route targets in extended communities (RFC 4360) are applicable. BloodyBGP does not use IPv6 route targets (RFC 5701).

## Differences from GoBGP and RustyBGP

| Subject | GoBGP and RustyBGP | BloodyBGP | Cause |
|---|---|---|---|
| Best route of a prefix with more than one RD | RustyBGP compares only the routes of one RD | All RDs are compared | RFC 4364 |
| Routes that you added to a VRF | They must have an import route target | They are always in their VRF | RFC 4364: the sites of one router do not need a route target |
| Label | GoBGP uses 0 if Zebra does not operate | From 16 | RFC 3032: 0 is a reserved label |
| `id` of two VRFs | Can be the same | Must be different | One Linux table can have the routes of only one VRF |
| Incorrect name | Permitted | Refused | Linux cannot use such a name for a device |
| Same RD and prefix in two VRFs | The second route replaces the first one | Refused | The first VRF must not lose its route |
| EVPN routes of the types 1, 4, and 5 in a VRF | GoBGP keeps the RD from the request | Refused | The RD must be that of the VRF |

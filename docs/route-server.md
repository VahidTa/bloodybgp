# Route server

At an internet exchange, many routers connect to one network. A route server sends the routes of each router to the other routers. Thus, each router has only one BGP session, and not one session with each other router.

A route server does not forward traffic. The routers send the traffic directly to each other (RFC 7947).

## Add clients

```sh
bldctl neighbor add 192.0.2.11 as 65011 --port 179 --route-server-client
bldctl neighbor add 192.0.2.12 as 65012 --port 179 --route-server-client
```

In the configuration file, use a [peer group](peer-groups.md) for the settings that are the same:

```json
{
  "global": { "local_as": 65000, "router_id": "192.0.2.1" },
  "peer_groups": [
    { "name": "exchange", "route_server_client": true, "max_prefixes": 5000 }
  ],
  "peers": [
    { "peer_ip": "192.0.2.11", "remote_as": 65011, "peer_group": "exchange" },
    { "peer_ip": "192.0.2.12", "remote_as": 65012, "peer_group": "exchange" }
  ]
}
```

A group can also give this setting to [dynamic neighbors](peer-groups.md#dynamic-neighbors).

A client must have an AS number that is different from the AS number of the route server. A client cannot be a route reflector client or an [unnumbered peer](unnumbered.md), and its `next_hop` cannot be `self`.

> **Note:** BloodyBGP does not put its AS number in the AS path. Some routers refuse a route if the AS path does not start with the AS number of the peer. Disable this check on the clients. For example, use `no bgp enforce-first-as` in FRR.

## Operation

- BloodyBGP does not change the next hop, the AS path, the MED, or the communities of a route.
- Each client gets the best route that it can use. If a policy rejects the best route for one client, this client gets the subsequent route.
- A client does not get its own routes, or routes with its AS number in the AS path.
- BloodyBGP also sends routes with the community `no-export`, and the community stays. The client must obey it.
- Clients exchange all [address families](address-families.md) that they enable.

BloodyBGP keeps the routes of the clients apart from all other routes:

- Peers that are not clients do not get these routes, and the clients do not get other routes. This includes the routes that you add with a command.
- `bldctl global rib` does not show these routes. They do not go into the Linux kernel or into a [VRF](vrf.md).

## Look at the routes

```sh
bldctl neighbor 192.0.2.11 adj-in
bldctl neighbor 192.0.2.11 adj-out
```

The first command shows the routes from the client. The second command shows the routes that BloodyBGP sends to the client.

With the gRPC API, `gobgp neighbor 192.0.2.11 local` shows all routes that this client can get.

The [metric](monitoring.md#prometheus-metrics) `bloodybgp_route_server_paths` gives the number of routes from the clients.

## Policies

Only the policies of the client apply. The global policies do not apply, as in GoBGP.

```sh
bldctl neighbor update 192.0.2.11 --import from-members --export to-members
```

If RFC 8212 is [enabled](configuration.md#require-policies-for-external-peers), each client must have an import policy and an export policy.

## ADD-PATH

With [ADD-PATH](configuration.md#peer-settings), a client can get more than one path for a prefix. The client then selects its best path. RFC 7947 recommends that the route server only sends more paths, and does not receive them:

```sh
bldctl neighbor update 192.0.2.11 --add-path-send
```

## Graceful Restart

[Graceful Restart](graceful-restart.md) operates for clients. If a client restarts, the other clients keep its routes.

A long-lived `stale` route goes only to clients that support Long-Lived Graceful Restart. The other clients get a different route, or no route.

[BFD](bfd.md) finds only failures between the route server and a client. It does not find failures between two clients.

# Concepts

This page gives the BGP concepts that you must know to use BloodyBGP.

## Autonomous system

An autonomous system (AS) is a network that one organization controls. Each AS has a number. BloodyBGP uses 4-byte AS numbers.

## Peer

A peer is a router that has a BGP session with BloodyBGP. The `bldctl` command uses the word `neighbor` for a peer, as GoBGP does.

- An **external peer** (eBGP) has a different AS number.
- An **internal peer** (iBGP) has the same AS number.

The rules for external peers and internal peers are different. For example, BloodyBGP adds its AS number to a route only when it sends the route to an external peer.

## Session states

A session goes through these states:

| State | Meaning |
|---|---|
| `idle` | There is no session. |
| `connect` | The daemon tries to make a TCP connection. |
| `active` | The daemon waits for a TCP connection. |
| `opensent` | The daemon sent its OPEN message. |
| `openconfirm` | The two routers accepted the OPEN messages. |
| `established` | The session is up. The routers can send routes. |

## Route tables

BloodyBGP has three types of table:

| Table | Contents | Command |
|---|---|---|
| Adj-RIB-In | Routes that a peer sent, after the import policy | `bldctl neighbor <ip> adj-in` |
| Loc-RIB | The best route for each prefix | `bldctl global rib` |
| Adj-RIB-Out | Routes that BloodyBGP sends to a peer | `bldctl neighbor <ip> adj-out` |

A route goes through the tables in this sequence:

1. A peer sends a route.
2. The import policy accepts, changes, or rejects the route.
3. BloodyBGP puts the route in the Adj-RIB-In.
4. BloodyBGP selects the best route for the prefix.
5. The export policy accepts, changes, or rejects the best route for each peer.
6. BloodyBGP sends the route to the peer.

## Best route

If there is more than one route for a prefix, BloodyBGP compares the routes. The first difference gives the best route:

1. Highest LOCAL_PREF
2. Shortest AS path
3. Lowest origin (`igp`, then `egp`, then `incomplete`)
4. Lowest MED, for routes from the same adjacent AS
5. External route before internal route
6. Lowest router ID, or lowest originator ID for a reflected route
7. Shortest cluster list
8. Lowest peer address
9. Lowest path ID, for ADD-PATH routes

## Route reflection

Usually, a router does not send a route from one internal peer to a different internal peer. Thus, each internal router must have a session with all other internal routers.

A route reflector removes this requirement. It sends routes between its clients and the other internal peers. To make a peer a client, set `rr_client` to `true`.

## Graceful Restart

Graceful Restart keeps routes for a short time when a session stops. This prevents a loss of traffic while a router starts again. The two routers must agree to use it. Refer to [Graceful Restart](graceful-restart.md).

## Active and passive peers

- An **active** peer: BloodyBGP starts the TCP connection.
- A **passive** peer: BloodyBGP waits for the TCP connection.

A new peer is passive if you do not set `passive` to `false`. A minimum of one router must be active. If the two routers are active, BGP keeps one connection and closes the other one.

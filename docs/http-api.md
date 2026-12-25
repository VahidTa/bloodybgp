# HTTP API

The HTTP API uses JSON. The default address is `http://127.0.0.1:8080`. If the daemon has a token, send it with each request. Refer to [API security](api-security.md).

## Status and configuration

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/` | Show the version and all paths | 200 |
| `GET` | `/health` | Show if the daemon operates | 200 |
| `GET` | `/global` | Show the AS number and the number of peers and routes | 200 |
| `GET` | `/metrics` | Show the Prometheus metrics | 200 |
| `GET` | `/config` | Export the configuration | 200 |
| `POST` | `/config/reload` | Load the configuration file, or the configuration in the request | 200 |

## Peers

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/peers` | Show all peers | 200 |
| `POST` | `/peers` | Add a peer | 201 |
| `GET` | `/peers/{ip}` | Show one peer | 200 |
| `PATCH` | `/peers/{ip}` | Change some settings of a peer | 200 |
| `DELETE` | `/peers/{ip}` | Remove a peer | 204 |
| `POST` | `/peers/{ip}/enable` | Enable a peer | 200 |
| `POST` | `/peers/{ip}/disable` | Disable a peer | 200 |
| `POST` | `/peers/{ip}/reset` | Reset the session | 202 |
| `POST` | `/peers/{ip}/refresh` | Ask the peer to send its routes again | 202 |
| `POST` | `/peers/{ip}/policy` | Replace the policies of a peer | 200 |
| `GET` | `/peers/{ip}/adj-in` | Show the routes from the peer | 200 |
| `GET` | `/peers/{ip}/adj-out` | Show the routes that the daemon sends to the peer | 200 |

Refer to the [peer settings](configuration.md#peer-settings) for the fields.

### Add a peer

```sh
curl -X POST http://127.0.0.1:8080/peers -H "Content-Type: application/json" \
  -d '{"peer_ip":"10.0.0.2","remote_as":65002,"description":"peer-b"}'
```

For an [unnumbered peer](unnumbered.md), send `interface` and not `peer_ip`. In the paths, `{ip}` is then the name of the interface.

For a peer in a [VRF](vrf.md#connect-a-customer-router), also send `vrf`. In the paths, `{ip}` is then `<ip>@<vrf>`, for example `192.168.1.2@red`.

### Change a peer

Send only the fields that you want to change:

```sh
curl -X PATCH http://127.0.0.1:8080/peers/10.0.0.2 -H "Content-Type: application/json" \
  -d '{"hold_time":30,"description":"edge router"}'
```

The answer has three fields:

| Field | Meaning |
|---|---|
| `peer` | The peer with its new settings |
| `session_reset` | `true` if the change reset the session |
| `needs_soft_reset_in` | `true` if you must reset the session to apply the new import policy to the routes that are not unicast routes |

- To change the settings of a dynamic neighbor, change its group.
- To remove a list, send an empty list.
- To remove the password, send an empty `auth_password`.
- You cannot change `peer_ip`, `vrf`, or `admin_down`. Use the paths `enable` and `disable` for the last one.
- If one field is not correct, nothing changes.

### Graceful Restart of a peer

`GET /peers/{ip}` shows these fields for [Graceful Restart](graceful-restart.md):

| Field | Meaning |
|---|---|
| `gr_notification_negotiated` | `true` if the two routers use RFC 8538 in this session |
| `llgr_negotiated` | Address families with Long-Lived Graceful Restart in this session |
| `gr_stale_families` | Address families that can have `stale` routes now |
| `llgr_stale_families` | Address families whose long-lived `stale` time runs now |

## Peer groups and dynamic neighbors

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/peer-groups` | Show all peer groups | 200 |
| `POST` | `/peer-groups` | Add a peer group | 201 |
| `PATCH` | `/peer-groups/{name}` | Change some settings of a group | 200 |
| `DELETE` | `/peer-groups/{name}` | Remove a group that is not in use | 204 |
| `GET` | `/dynamic-neighbors` | Show the prefixes | 200 |
| `POST` | `/dynamic-neighbors` | Accept connections from a prefix | 201 |
| `DELETE` | `/dynamic-neighbors` | Do not accept new connections from a prefix | 204 |

```sh
curl -X POST http://127.0.0.1:8080/peer-groups -H "Content-Type: application/json" \
  -d '{"name":"edge","remote_as":65002,"hold_time":30}'

curl -X POST http://127.0.0.1:8080/dynamic-neighbors -H "Content-Type: application/json" \
  -d '{"prefix":"10.1.0.0/16","peer_group":"edge"}'
```

The answer to `PATCH` has the fields `peer_group`, `sessions_reset`, and `needs_soft_reset_in`. The second field is the number of sessions that the change reset. Refer to [Peer groups and dynamic neighbors](peer-groups.md).

## Routes

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/rib` | Show the best routes | 200 |
| `POST` | `/rib` | Add a route | 201 |
| `DELETE` | `/rib` | Remove a route that you added | 204 |

| Parameter | Example | Function |
|---|---|---|
| `family` | `?family=ipv6` | Use only one address family |
| `prefix` | `?prefix=203.0.113.0/24` | Show only one prefix. Only for IPv4 unicast and IPv6 unicast |

The parameter `family` also operates with `adj-in` and `adj-out`.

```sh
curl -X POST http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24","next_hop":"192.0.2.1","communities":["65001:100"]}'

curl -X DELETE http://127.0.0.1:8080/rib -H "Content-Type: application/json" \
  -d '{"prefix":"203.0.113.0/24"}'
```

| Field of a route | Default |
|---|---|
| `prefix`, `next_hop` | You must give these fields |
| `origin` | `igp` |
| `local_pref` | `100` |
| `med` | none |
| `communities`, `ext_communities`, `large_communities` | none |

The other address families have different fields. Refer to [Address families](address-families.md).

## VRFs

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/vrfs` | Show the VRFs | 200 |
| `POST` | `/vrfs` | Add a VRF | 201 |
| `DELETE` | `/vrfs/{name}` | Remove a VRF and the routes that you added to it. If the VRF has peers, the status is 409 | 204 |
| `GET` | `/vrfs/{name}/rib` | Show the best routes of a VRF | 200 |

```sh
curl -X POST http://127.0.0.1:8080/vrfs -H "Content-Type: application/json" \
  -d '{"name":"red","rd":"65001:1","import_rt":["65001:100"],"export_rt":["65001:100"]}'
```

To add a route to a VRF, or to remove it, use `/rib` with the field `vrf`. Refer to [VRFs](vrf.md#add-and-remove-routes).

## Policies

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/policies/prefix-sets` | Show the prefix sets | 200 |
| `POST` | `/policies/prefix-sets` | Add or replace a prefix set | 201 |
| `DELETE` | `/policies/prefix-sets/{name}` | Remove a prefix set | 204 |
| `GET` | `/policies` | Show the policies | 200 |
| `POST` | `/policies` | Add or replace a policy | 201 |
| `DELETE` | `/policies/{name}` | Remove a policy | 204 |

You cannot remove a prefix set that a policy uses, or a policy that a peer, a peer group, or the global lists use. The status is then 409, and the message tells you the user. If there is a special character in the name, encode it in the path, for example `%20` for a space.

The JSON format is the same as in the configuration file. Refer to [Route policies](route-policies.md).

## RPKI and BMP

| Method | Path | Function | Status |
|---|---|---|---|
| `GET` | `/rpki/roas` | Show the ROAs | 200 |
| `POST` | `/rpki/roas` | Add a ROA | 201 |
| `DELETE` | `/rpki/roas` | Remove a ROA | 204 |
| `GET` | `/rpki/rtr` | Show the RPKI caches | 200 |
| `POST` | `/rpki/rtr` | Add an RPKI cache | 201 |
| `DELETE` | `/rpki/rtr/{addr}` | Remove an RPKI cache | 204 |
| `GET` | `/rpki/validate?prefix=&asn=` | Examine a prefix and an AS number | 200 |
| `GET` | `/bmp` | Show the BMP collectors | 200 |
| `POST` | `/bmp` | Add a BMP collector | 201 |
| `DELETE` | `/bmp/{addr}` | Remove a BMP collector | 204 |

## System routes

| Method | Path | Function | Code |
|---|---|---|---|
| `GET` | `/kernel` | Show the status, the next hops, and the VRFs | 200 |
| `POST` | `/kernel` | Change `enabled`, `metric`, or `redistribute` | 200 |
| `GET` | `/kernel/routes` | Show the installed and the refused routes | 200 |

```sh
curl -X POST http://127.0.0.1:8080/kernel -H "Content-Type: application/json" \
  -d '{"enabled":true,"redistribute":["connect"]}'
```

A field that is not in the request keeps its value. Refer to [System routes](system-routes.md).

## Errors

An error has a code and a message:

```json
{ "code": "invalid_hold_time", "message": "hold_time must be 0 or >= 3" }
```

| Status | Meaning |
|---|---|
| 400 | A value is not correct |
| 401 | The token is missing or not correct |
| 404 | The item does not exist |
| 409 | The item exists or is in use, or the session is not established |
| 422 | The JSON is not correct |

# Graceful Restart

Graceful Restart (RFC 4724) keeps routes for a short time while a router starts again. The other routers continue to send traffic during this time.

There are two functions:

| Function | What BloodyBGP does |
|---|---|
| A peer starts again | BloodyBGP keeps the routes of the peer |
| BloodyBGP starts again | The peers keep the routes of BloodyBGP |

There are also two extensions. They are disabled by default:

| Extension | Function |
|---|---|
| [After a NOTIFICATION message](#after-a-notification-message) (RFC 8538) | Graceful Restart also applies when a session ends with an error |
| [Long-Lived Graceful Restart](#long-lived-graceful-restart) (RFC 9494) | The routes stay for hours or days, with the lowest priority |

## Enable Graceful Restart for a peer

Set `gr_enabled` to `true` for the peer:

```json
{ "peer_ip": "10.0.0.2", "remote_as": 65002, "gr_enabled": true, "gr_restart_time": 120 }
```

You can also use `bldctl`:

```sh
bldctl neighbor add 10.0.0.2 as 65002 --gr
```

`gr_restart_time` tells the peer how many seconds it must wait for BloodyBGP. The default is 120 seconds.

Enable Graceful Restart on the other router also. If only one router uses it, the routes are not kept.

## When a peer starts again

1. The TCP connection stops. BloodyBGP keeps the routes and gives them the mark `stale`.
2. The peer connects again and sends its routes.
3. The peer sends End-of-RIB. BloodyBGP removes the routes that the peer did not send again.

If End-of-RIB does not come, BloodyBGP removes the `stale` routes after 360 seconds. To change this time, set `gr_stale_time` in the `global` section.

BloodyBGP removes the routes immediately in these conditions:

- The peer sends a NOTIFICATION message. For the exception, refer to [After a NOTIFICATION message](#after-a-notification-message).
- The hold time ends. The same exception applies.
- An operator resets or disables the peer.
- The peer does not come back before its restart time ends. For the exception, refer to [Long-Lived Graceful Restart](#long-lived-graceful-restart).
- The peer tells BloodyBGP that it did not keep its forwarding state.

## After a NOTIFICATION message

Without this extension, a NOTIFICATION message or the end of the hold time removes the routes. With it, BloodyBGP keeps the routes in these conditions also (RFC 8538).

Set `gr_notification` to `true` for the peer:

```json
{ "peer_ip": "10.0.0.2", "remote_as": 65002, "gr_enabled": true, "gr_notification": true }
```

```sh
bldctl neighbor add 10.0.0.2 as 65002 --gr-notification
```

Enable the extension on the other router also. If only one router uses it, nothing changes.

### Hard Reset

Some events must remove the routes. For these events, the routers send a Hard Reset message. It contains the initial cause.

| Event | BloodyBGP sends | Routes |
|---|---|---|
| The peer has too many prefixes | Hard Reset | removed |
| An operator resets, disables, or removes the peer | Hard Reset | removed |
| The daemon stops, and `graceful_restart` is `false` | Hard Reset | removed |
| Two connections occur at the same time | Usual message | stay |
| The hold time ends | Usual message | stay |
| A message has an error | Usual message | stay |

`bldctl neighbor <ip>` shows the cause of the last Hard Reset:

```text
  Last error:       notification 6/9 (hard reset, 6/2)
```

If a peer resets the session many times, the `stale` routes stay. But `gr_stale_time` starts only at the first return of the peer. When it ends, BloodyBGP removes the routes that the peer did not send again.

## Long-Lived Graceful Restart

The usual restart time is short. With this extension, the routes stay after the restart time for a second, longer time (RFC 9494). Use it if an old route is better than no route.

```json
{ "peer_ip": "10.0.0.2", "remote_as": 65002, "gr_enabled": true, "llgr_enabled": true, "llgr_families": ["ipv4", "ipv6"], "llgr_stale_time": 86400 }
```

```sh
bldctl neighbor add 10.0.0.2 as 65002 --llgr-families ipv4,ipv6 --llgr-time 86400
```

`llgr_families` contains the address families that use this function. There is no default, because RFC 9494 tells the operator to select each family. Use `ipv4`, `ipv6`, and the names in [Address families](address-families.md).

`llgr_stale_time` is a time in seconds. It has two functions:

- BloodyBGP tells the peer to keep the routes of BloodyBGP for this time.
- It is the maximum time that BloodyBGP keeps the routes of the peer. If the peer asks for a shorter time, the shorter time applies.

The default is 86400 seconds (one day). This time is the same for all families in `llgr_families`.

> **Caution:** An old route can send traffic to an incorrect destination. RFC 9494 recommends this function only for some networks and address families. Read section 5 of the RFC before you enable it.

### What occurs

1. The session stops, and the restart time ends. If the restart time is zero, this step occurs immediately.
2. BloodyBGP adds the community `LLGR_STALE` (`65535:6`) to the routes. It removes the routes with the community `NO_LLGR` (`65535:7`). The peer or an import policy can add this community.
3. All other usable routes for the same prefix are better than these routes.
4. BloodyBGP sends these routes only to peers that have Long-Lived Graceful Restart. For other peers, it withdraws them.
5. The peer comes back, sends its routes, and sends End-of-RIB. BloodyBGP then removes the old routes.
6. If the peer does not come back, BloodyBGP removes the routes at the end of `llgr_stale_time`.

A new session does not start the time again. The time stops only when End-of-RIB comes.

If the peer tells BloodyBGP that it did not keep its forwarding state, BloodyBGP removes the routes.

[System routes](system-routes.md) stay in the kernel while the old route is the best route.

### Routes with LLGR_STALE from a peer

If `llgr_enabled` is `true` for a peer, its routes with `LLGR_STALE` have the lowest priority. A policy cannot remove this community from the routes that BloodyBGP sends.

To prevent that a peer keeps a route for a long time, add `NO_LLGR` with an export policy. Policies accept the names `llgr-stale` and `no-llgr`.

### Show the condition

```sh
bldctl neighbor 10.0.0.2
```

```text
  Graceful Restart: notification=true long_lived=ipv4,ipv6
  Stale routes:     ipv4,ipv6 (long-lived: ipv4)
```

The first line shows what the two routers use in this session. The second line shows the families with `stale` routes.

## Restart BloodyBGP without a loss of routes

1. Enable Graceful Restart for the peers.
2. Set `graceful_restart` to `true` in the `global` section:

   ```json
   { "global": { "graceful_restart": true, "gr_deferral_time": 360 } }
   ```

3. Start the daemon with this configuration.
4. To restart the daemon, stop it with `SIGTERM` and start it again before `gr_restart_time` ends.

You can use the option `--graceful-restart` (or `-r`) as an alternative to step 2. GoBGP and RustyBGP have the same option. The environment variable `BLOODYBGP_GRACEFUL_RESTART` has the same function.

> **Caution:** BloodyBGP does not save the routes that you add with the API or with `bldctl`. After a restart, add these routes again before the peers finish. If you do not, the peers remove them.

> **Note:** With this setting, the peers also keep the routes when you stop the daemon permanently. To prevent this, disable the peers before you stop the daemon.

## What occurs during the restart

1. The daemon stops. It closes the connections and does not send a NOTIFICATION message to these peers.
2. The daemon starts. It tells the peers that it started again.
3. The peers send their routes and End-of-RIB.
4. BloodyBGP waits until all peers with Graceful Restart sent End-of-RIB. It does this for each address family.
5. BloodyBGP sends its routes and End-of-RIB to all peers.

BloodyBGP does not wait for a peer that is disabled, that does not use Graceful Restart, or that also starts again.

`gr_deferral_time` is the maximum time for step 4. It starts with the first session. The default is 360 seconds.

> **Note:** If a peer with Graceful Restart does not come back, all other peers wait until `gr_deferral_time` ends.

To see if the restart is complete, examine the field `restarting`:

```sh
curl http://127.0.0.1:8080/global
```

## Limits

- `llgr_stale_time` is the same for all address families of a peer.
- BloodyBGP does not send long-lived `stale` routes to internal peers without the extension. This procedure is optional (RFC 9494, section 4.6).
- After a second reset, the routes of the last session get their restart time first. The routes that already have `LLGR_STALE` keep it.
- The Forwarding State bit is always set after a restart, as in GoBGP. With [system routes](system-routes.md), the installed routes stay in the kernel during the restart. Without them, BloodyBGP does not forward traffic.

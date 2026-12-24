# Graceful Restart

Graceful Restart (RFC 4724) keeps routes for a short time while a router starts again. The other routers continue to send traffic during this time.

There are two functions:

| Function | What BloodyBGP does |
|---|---|
| A peer starts again | BloodyBGP keeps the routes of the peer |
| BloodyBGP starts again | The peers keep the routes of BloodyBGP |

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

BloodyBGP removes the routes immediately in these conditions:

- The peer sends a NOTIFICATION message.
- The hold time ends.
- An operator resets or disables the peer.
- The peer does not come back before its restart time ends.
- The peer tells BloodyBGP that it did not keep its forwarding state.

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

- BloodyBGP does not support Graceful Restart after a NOTIFICATION message (RFC 8538).
- BloodyBGP does not support Long-Lived Graceful Restart (RFC 9494).
- The Forwarding State bit is always set after a restart, as in GoBGP. With [system routes](system-routes.md), the installed routes stay in the kernel during the restart. Without them, BloodyBGP does not forward traffic.

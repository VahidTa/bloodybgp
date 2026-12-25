# Troubleshooting

## First checks

1. Make sure that the daemon operates:

   ```sh
   bldctl health
   ```

2. Show the state of the peer:

   ```sh
   bldctl neighbor 10.0.0.2
   ```

3. Read the line `Last error`.

## The session does not become established

| Condition | Possible cause | Correction |
|---|---|---|
| The state stays `idle` or `active` | The two routers are passive | Set `passive` to `false` on one router |
| The state stays `idle` or `active` | The port is not correct | Make sure that `peer_port` is the port of the other router |
| The state stays `idle` or `active` | The daemon listens only on `127.0.0.1` | Set `listen_addr` to an address that the peer can reach |
| The state stays `idle` or `active` | The TCP MD5 passwords are different | Set the same password on the two routers |
| The state stays `idle` or `active` | A firewall blocks the port | Permit the BGP port in the firewall |
| The peer refuses the session | The AS number is not correct | Compare `remote_as` with the AS number of the peer |
| `Last error` is `bfd down` | BFD found a failure of the path | Refer to [BFD](bfd.md#problems) |
| The state of the peer is `admin_down` | An operator disabled the peer | Run `bldctl neighbor 10.0.0.2 enable` |

BloodyBGP accepts connections only from the addresses in its configuration. The peer must connect from the address in `peer_ip`.

## A route is not in the table

1. Look for the route in the Adj-RIB-In:

   ```sh
   bldctl neighbor 10.0.0.2 adj-in
   ```

2. If the route is not there, examine the import policy. A policy possibly rejected the route.
3. Make sure that the AS path does not contain your AS number. BloodyBGP rejects such a route because it is a loop.
4. Ask the peer to send its routes again:

   ```sh
   bldctl neighbor 10.0.0.2 softreset
   ```

## A peer does not receive a route

1. Look for the route in the Loc-RIB:

   ```sh
   bldctl global rib 203.0.113.0/24
   ```

2. Look for the route in the Adj-RIB-Out:

   ```sh
   bldctl neighbor 10.0.0.2 adj-out
   ```

3. If the route is only in the Loc-RIB, examine these possible causes:
   - The export policy rejects the route.
   - The route came from an internal peer, and the other peer is also internal. Use route reflection.
   - The route has the community `NO_EXPORT` or `NO_ADVERTISE`.
   - The route came from the same peer.

## A route is not in the Linux kernel

1. Make sure that the status is `active`:

   ```sh
   bldctl kernel
   ```

2. Look for the route and the cause:

   ```sh
   bldctl kernel routes
   ```

3. If the cause is `not permitted (CAP_NET_ADMIN is needed)`, start the daemon as `root` or [set the capability](system-routes.md#enable-the-function).
4. If the next hop is `unreachable`, add a kernel route to it. BGP routes do not make a next hop reachable.
5. If the route is in the table but not in the list, make sure that it came from a peer. BloodyBGP does not install the routes that you added.

## The daemon does not start

| Message | Correction |
|---|---|
| `failed to bind` with `Permission denied` | Refer to [Permission for port 179](installation.md#permission-for-port-179). |
| Other `failed to bind` messages | A different program uses the port. Stop the program or use a different port. |
| `refusing to start the HTTP API on non-loopback address ... without authentication` | Set an API token, or set `BLOODYBGP_HTTP_LISTEN=127.0.0.1`. |
| `the API token is too short` | Use a token with 16 characters or more. |
| `auth_password needs TCP MD5 support` | Remove the password, or run the daemon on Linux. |

## bldctl does not connect

1. Make sure that the address is correct. The default is `127.0.0.1:8080`.
2. If the answer is `missing or invalid API token`, set `BLDCTL_TOKEN` or `BLDCTL_TOKEN_FILE`.

## Report a problem

Open an [issue on GitHub](https://github.com/VahidTa/bloodybgp/issues). Include this data:

- The version of Blood and the operating system
- The output of `bldctl config show`
- The output of `bldctl neighbor <ip>`
- The steps that cause the problem

> **Caution:** Examine the data before you publish it. The configuration can contain addresses that must stay private.

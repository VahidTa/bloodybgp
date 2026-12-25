# Settings

You can give settings to BloodyBGP with a configuration file, environment variables, or an API. This page describes the first two.

## Configuration file

The configuration file is a JSON file. Give its path when you start the daemon:

```sh
sudo ./bloodybgp --config /etc/bloodybgp/config.json
```

- `sudo` is necessary for port 179. Refer to [Permission for port 179](installation.md#permission-for-port-179) for alternatives.
- `./` tells the shell that the program is in the current folder. If you [installed the programs](installation.md#install-the-programs), write `bloodybgp` without `./`.
- `/etc/bloodybgp/config.json` is an example. Use the path of your file.

Every field has a default value, but a peer must have `peer_ip` and `remote_as`, or `interface`. The `remote_as` can also come from a [peer group](peer-groups.md). The file [`examples/bloodybgp.json`](https://github.com/VahidTa/bloodybgp/blob/main/examples/bloodybgp.json) is a complete example.

| Section | Contents |
|---|---|
| `global` | The settings of the daemon |
| `peers` | A list of peers |
| `peer_groups` | A list of [peer groups](peer-groups.md) with `name` and peer settings |
| `dynamic_neighbors` | A list of [prefixes](peer-groups.md#dynamic-neighbors) with `prefix` and `peer_group` |
| `prefix_sets`, `policies` | Refer to [Route policies](route-policies.md) |
| `global_import_policies`, `global_export_policies` | Policies for the peers that do not have their own policies |
| `default_import_accept`, `default_export_accept` | The result when no global policy makes a decision. The default is `true` |
| `static_roas` | A list of ROAs with `prefix`, `asn`, and `max_len` |
| `rtr_servers` | A list of RPKI caches with `address` and `port` (default 3323) |
| `bmp_collectors` | A list of BMP collectors with `address`, `port`, and `policy` (`pre`, `post`, or `both`) |
| `vrfs` | A list of [VRFs](vrf.md) with `name`, `id`, `rd`, `import_rt`, and `export_rt` |
| `kernel` | The [system routes](system-routes.md) with `enabled`, `metric`, and `redistribute` |

## Options and environment variables

An environment variable has priority over the configuration file.

| Variable or option | Field in `global` | Default | Function |
|---|---|---|---|
| `--config`, `-c`, `BLOODYBGP_CONFIG` | – | none | Path of the configuration file |
| `BLOODYBGP_AS` | `local_as` | `65001` | AS number of the daemon |
| `BLOODYBGP_ROUTER_ID` | `router_id` | `1.1.1.1` | Router ID |
| `BLOODYBGP_LISTEN` | `listen_addr` | `127.0.0.1` | Address for BGP |
| `BLOODYBGP_PORT` | `bgp_port` | `179` | Port for BGP |
| `BLOODYBGP_HTTP_LISTEN` | `http_listen_addr` | same as `listen_addr` | Address for the HTTP API |
| `BLOODYBGP_HTTP_PORT` | `http_port` | `8080` | Port for the HTTP API |
| `BLOODYBGP_GRPC_LISTEN` | `grpc_listen_addr` | `127.0.0.1` | Address for the gRPC API |
| `BLOODYBGP_GRPC_PORT` | `grpc_port` | `50051` | Port for the gRPC API. `0` disables the API |
| `BLOODYBGP_GRPC_TLS_CERT` | `grpc_tls_cert` | none | File with the TLS certificate |
| `BLOODYBGP_GRPC_TLS_KEY` | `grpc_tls_key` | none | File with the TLS private key |
| `BLOODYBGP_API_TOKEN` | `api_token` | none | Token for the two APIs |
| `BLOODYBGP_API_TOKEN_FILE` | `api_token_file` | none | File that contains the token |
| `BLOODYBGP_EBGP_REQUIRES_POLICY` | `ebgp_requires_policy` | `false` | External peers must have a policy (RFC 8212) |
| `--graceful-restart`, `-r`, `BLOODYBGP_GRACEFUL_RESTART` | `graceful_restart` | `false` | Refer to [Graceful Restart](graceful-restart.md) |
| `BLOODYBGP_KERNEL_ROUTES` | `enabled` in `kernel` | `false` | Install routes in the Linux kernel. Refer to [System routes](system-routes.md) |
| – | `max_dynamic_neighbors` | `100` | Maximum number of [dynamic neighbors](peer-groups.md#dynamic-neighbors). `0` is no limit |
| – | `gr_deferral_time` | `360` | Maximum time in seconds to hold the routes after a restart |
| – | `gr_stale_time` | `360` | Maximum time in seconds to wait for End-of-RIB of a peer that came back |

- An empty variable has the same result as no variable.
- If the value of a variable is not correct, the daemon shows an error and does not start.
- If a signal such as `SIGTERM` stops the daemon, it first removes its routes from the kernel. A second signal does not interrupt this.

To accept connections on all IPv4 and IPv6 addresses, use the listen address `::`.

> **Note:** Port 179 needs [administrator permissions](installation.md#permission-for-port-179).

> **Note:** Two daemons on one computer must have different ports. This includes the gRPC port.

## Peer settings

The column "New session" tells you if a change with `bldctl neighbor update` resets the session.

| Field | Default | New session | Function |
|---|---|---|---|
| `peer_ip` | – | – | IPv4 or IPv6 address of the peer |
| `interface` | – | – | Interface of the peer, as an alternative to `peer_ip`. Refer to [Unnumbered peers](unnumbered.md) |
| `vrf` | none | – | [VRF](vrf.md#connect-a-customer-router) of the peer. You cannot change it. Remove the peer and add it again |
| `remote_as` | – | yes | AS number of the peer. Optional with `interface` |
| `peer_group` | none | – | [Peer group](peer-groups.md) that gives the other settings |
| `peer_port` | `179` | no | BGP port of the peer |
| `passive` | `true` | no | If `true`, the daemon waits for a connection from the peer |
| `hold_time` | `90` | yes | Maximum time in seconds between two messages. Use 0 or a minimum of 3 |
| `description` | empty | no | Text for the operator |
| `admin_down` | `false` | – | If `true`, the peer is disabled |
| `rr_client` | `false` | yes | The peer is a client of this route reflector |
| `route_server_client` | `false` | yes | The peer is a client of this [route server](route-server.md) |
| `import_policies`, `export_policies` | none | no | Names of the policies |
| `default_import_accept`, `default_export_accept` | `true` | no | The result when no policy makes a decision |
| `max_prefixes` | `0` | no | Maximum number of prefixes from the peer. If BloodyBGP [keeps the received routes](route-policies.md#received-routes), the rejected routes are included. `0` is no limit |
| `max_tx_bytes` | `16777216` | no | Maximum number of bytes that wait for the peer. Refer to [Large tables](limits.md#large-tables) |
| `families` | none | yes | More address families. Refer to [Address families](address-families.md) |
| `flowspec_validate` | `true` | no | Compare flowspec rules with the unicast routes |
| `prefix_sid` | `false` | no | Exchange the Prefix-SID attribute with an external peer |
| `next_hop` | empty | no | `self` or `unchanged`, for the VPN, EVPN, and BGP-LS routes |
| `site_of_origin` | none | yes | [Site of Origin](vrf.md#customer-with-two-connections) of a peer in a VRF |
| `as_override` | `false` | yes | Replace the AS number of a peer in a VRF. Refer to [Sites with the same AS number](vrf.md#sites-with-the-same-as-number) |
| `gr_enabled` | `false` | yes | Use Graceful Restart |
| `gr_restart_time` | `120` | yes | Restart time in seconds. The maximum is 4095 |
| `gr_notification` | `false` | yes | Graceful Restart also [after a NOTIFICATION message](graceful-restart.md#after-a-notification-message). It needs `gr_enabled` |
| `llgr_enabled` | `false` | yes | Use [Long-Lived Graceful Restart](graceful-restart.md#long-lived-graceful-restart). It needs `gr_enabled` |
| `llgr_families` | none | yes | Address families for Long-Lived Graceful Restart. `llgr_enabled` needs a minimum of one |
| `llgr_stale_time` | `86400` | yes | Time in seconds for long-lived `stale` routes. The maximum is 16777215 |
| `add_path_send`, `add_path_recv` | `false` | yes | Send or receive more than one path for a prefix (RFC 7911) |
| `add_path_max_paths` | `4` | yes | Maximum number of paths for a prefix |
| `extended_next_hop` | `true` for an IPv6 address, `false` for an IPv4 address | yes | Use IPv6 next hops for IPv4 routes. Always on with `interface`. Refer to [Unnumbered peers](unnumbered.md#ipv4-routes-with-an-ipv6-next-hop) |
| `auth_password` | none | yes | Refer to [TCP MD5 passwords](tcp-md5.md) |
| `multihop_ttl`, `ttl_security` | `0` | yes | Refer to [Multihop and TTL security](multihop-ttl.md) |
| `bfd` | `false` | no | Find path failures fast. Refer to [BFD](bfd.md) |
| `bfd_min_tx_ms`, `bfd_min_rx_ms` | `1000` | no | Minimum time between BFD packets, in milliseconds |
| `bfd_multiplier` | `3` | no | Number of lost BFD packets that is a failure |
| `bfd_multihop` | `false` | no | Use BFD for a peer behind other routers |

IPv4 unicast and IPv6 unicast are always enabled.

## Reload the configuration

1. Change the configuration file.
2. Load the file again:

   ```sh
   bldctl config reload
   ```

BloodyBGP examines the full file first. If there is an error, nothing changes.

A reload has these results:

- BloodyBGP adds the new peers and removes the peers that are not in the file.
- A dynamic neighbor stays if the same group still has its prefix.
- A session stays up if its peer did not change.
- A change of `remote_as`, `auth_password`, `multihop_ttl`, or `ttl_security` resets the session.
- A change of `hold_time`, `families`, Graceful Restart, or ADD-PATH starts with the next session.
- A change of a policy starts immediately.

> **Note:** A reload does not change the AS number, the router ID, the addresses, the ports, the token, or the TLS files. To change these, start the daemon again.

> **Caution:** BloodyBGP does not write to the configuration file. If you add a peer, a policy, or a ROA with `bldctl` or an API, a reload or a restart removes it. To keep these items, export the configuration.

Routes that you added stay after a reload, but not after a restart.

## Export the configuration

```sh
bldctl config show > config.json
```

The export does not contain passwords or the token. Add them again before you start a daemon with this file. It also does not contain [dynamic neighbors](peer-groups.md#dynamic-neighbors), but it contains their prefixes.

## Require policies for external peers

RFC 8212 tells routers not to exchange routes with an external peer that has no policy. This prevents accidental route leaks. The function is disabled by default.

1. Set `ebgp_requires_policy` to `true` in the `global` section.
2. Assign a minimum of one import policy and one export policy to each external peer.
3. Reload the configuration.

BloodyBGP then operates as follows:

- It accepts no routes from an external peer that has no import policy.
- It sends no routes to an external peer that has no export policy.
- Global policies are also applicable.
- Internal peers do not change.

`default_import_accept` and `default_export_accept` are not policies. To permit all routes, assign a policy that accepts all routes.

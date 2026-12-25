# Monitoring

You can monitor BloodyBGP with the `bldctl` command, Prometheus, and BMP.

## Health check

```sh
curl http://127.0.0.1:8080/health
```

The status `ok` tells you that the daemon operates. If the API has a token, a request without the token gets only the status.

## Prometheus metrics

BloodyBGP supplies metrics at `/metrics` on the HTTP API.

1. Add this job to the Prometheus configuration:

   ```yaml
   scrape_configs:
     - job_name: bloodybgp
       static_configs:
         - targets: ["127.0.0.1:8080"]
   ```

2. If the API has a token, add the token file to the job:

   ```yaml
       authorization:
         credentials_file: /etc/bloodybgp.token
   ```

3. Start Prometheus again.

| Metric | Type | Meaning |
|---|---|---|
| `bloodybgp_info` | gauge | AS number, router ID, and version |
| `bloodybgp_peers_total` | gauge | Number of peers in the configuration |
| `bloodybgp_peers_established` | gauge | Number of peers with an established session |
| `bloodybgp_peer_up` | gauge | 1 if the session is up, 0 if it is down |
| `bloodybgp_peer_messages_in_total` | counter | BGP messages from the peer |
| `bloodybgp_peer_messages_out_total` | counter | BGP messages to the peer |
| `bloodybgp_peer_prefixes` | gauge | Prefixes from the peer |
| `bloodybgp_peer_tx_overflow_drops_total` | counter | Sessions that stopped because the send buffer was full |
| `bloodybgp_rib_prefixes` | gauge | Prefixes in the Loc-RIB |
| `bloodybgp_rib_paths` | gauge | Paths in the Adj-RIB-In |
| `bloodybgp_route_server_paths` | gauge | Paths from the clients of the [route server](route-server.md) |
| `bloodybgp_rpki_roas` | gauge | Number of ROAs |
| `bloodybgp_rpki_routes` | gauge | Routes in each RPKI state |
| `bloodybgp_rtr_servers_total` | gauge | Number of RPKI caches in the configuration |
| `bloodybgp_rtr_server_connected` | gauge | 1 if the cache session is up |
| `bloodybgp_rtr_serial` | gauge | Last serial number from the cache |
| `bloodybgp_bfd_session_up` | gauge | 1 if the BFD session of the peer is up. Only for peers with BFD |
| `bloodybgp_bfd_failures_total` | counter | Path failures that BFD found |
| `bloodybgp_bfd_packets_total` | counter | BFD packets. The label `direction` is `sent` or `received` |
| `bloodybgp_bfd_discarded_packets_total` | counter | BFD packets that are not correct. The label `reason` gives the cause |
| `bloodybgp_kernel_routes` | gauge | Routes for the Linux kernel. The label `state` is `installed` or `refused` |
| `bloodybgp_bmp_collectors_total` | gauge | Number of BMP collectors in the configuration |
| `bloodybgp_bmp_collector_connected` | gauge | 1 if the collector is connected |
| `bloodybgp_bmp_messages_sent_total` | counter | BMP messages to the collector |
| `bloodybgp_config_reloads_total` | counter | Number of correct configuration reloads |

## Recommended alerts

| Condition | Possible cause |
|---|---|
| `bloodybgp_peer_up == 0` for 5 minutes | The peer or the network has a failure |
| An increase of `bloodybgp_bfd_failures_total` | The path to the peer is not stable |
| `bloodybgp_rtr_server_connected == 0` for 15 minutes | The RPKI cache is not available |
| A sudden decrease of `bloodybgp_peer_prefixes` | The peer lost routes, or a policy changed |
| An increase of `bloodybgp_peer_tx_overflow_drops_total` | The peer reads messages too slowly |

## BMP

The BGP Monitoring Protocol (BMP, RFC 7854) sends the BGP messages to a collector. OpenBMP and pmacct are examples of collectors.

1. Add the collector:

   ```sh
   bldctl bmp add 192.0.2.20 --port 11019
   ```

2. Make sure that the collector is connected:

   ```sh
   bldctl bmp
   ```

You can add more than one collector.

The option `--policy` selects the routes that the collector receives:

| Value | Routes |
|---|---|
| `pre` | Routes before the import policy |
| `post` | Routes after the import policy |
| `both` (default) | The two types |

If a collector is not available, BloodyBGP tries to connect again after 1 second. The wait increases to a maximum of 32 seconds. The other collectors continue to receive data.

When a collector connects, it first receives the current routes of all address families of each peer. After the routes of a family, it receives End-of-RIB. If a peer has an import policy, this first group contains only routes after the policy.

A peer in a [VRF](vrf.md#connect-a-customer-router) has the peer type 1 and the RD of the VRF. Thus, the collector can tell two peers with the same address apart.

When a change of a policy or of the ROAs changes the result for received routes, BloodyBGP sends the new result to the collectors that receive the routes after the policy.

BloodyBGP does not send BMP statistics messages.

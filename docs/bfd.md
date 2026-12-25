# BFD

Bidirectional Forwarding Detection (BFD) finds a failure of the path to a peer in less than one second. BGP without BFD finds it when the hold time ends, usually after 90 seconds.

Two routers send small UDP packets to each other all the time. If no packet arrives during the detection time, the path has a failure. BloodyBGP then ends the BGP session and uses other routes.

BFD is disabled by default.

## Enable BFD

1. Enable BFD for the peer:

   ```sh
   bldctl neighbor update 10.0.0.2 --bfd --bfd-tx 300 --bfd-rx 300 --bfd-multiplier 3
   ```

2. Enable BFD on the other router.
3. If there is a firewall, permit the UDP ports 3784 and 4784.
4. Make sure that the BFD session is `up`:

   ```sh
   bldctl neighbor 10.0.0.2
   ```

In the configuration file:

```json
{
  "peer_ip": "10.0.0.2",
  "remote_as": 65002,
  "bfd": true,
  "bfd_min_tx_ms": 300,
  "bfd_min_rx_ms": 300,
  "bfd_multiplier": 3
}
```

A change of these settings does not reset the BGP session. The change of `bfd_multihop` starts a new BFD session.

## Settings

| Setting | Default | Function |
|---|---|---|
| `bfd` | `false` | Use BFD with this peer |
| `bfd_min_tx_ms` | `1000` | Minimum time between two packets that BloodyBGP sends, in milliseconds |
| `bfd_min_rx_ms` | `1000` | Minimum time between two packets that BloodyBGP can receive, in milliseconds |
| `bfd_multiplier` | `3` | Number of lost packets that is a failure |
| `bfd_multihop` | `false` | There are other routers between the two peers |

The two routers agree on the intervals. BloodyBGP sends at the larger of its `bfd_min_tx_ms` and the receive interval of the peer.

The detection time is the multiplier of the peer multiplied by the larger of `bfd_min_rx_ms` and the transmit interval of the peer. For example, 50 milliseconds and a multiplier of 3 give a detection time of 150 milliseconds.

> **Note:** Do not use a detection time that is shorter than necessary. A short delay on a busy computer then looks like a failure.

## Peers behind other routers

Set `bfd_multihop` on the two routers:

```sh
bldctl neighbor update 10.2.0.2 --bfd --bfd-multihop --multihop 5
```

A multihop session uses the UDP port 4784. A session on one network uses the port 3784.

For one network, BloodyBGP accepts only packets with TTL 255. An attacker on a different network cannot make such packets. For a multihop session, the minimum TTL is:

| Condition | Minimum TTL |
|---|---|
| `ttl_security` is set | The value of `ttl_security` |
| External peer with `multihop_ttl` | 256 minus `multihop_ttl` |
| External peer without `multihop_ttl` | 255 |
| Internal peer | No minimum |

## What occurs after a failure

1. BloodyBGP sends a NOTIFICATION message "Cease" with the subcode 10, "BFD Down" (RFC 9384).
2. It removes the routes of the peer. It does this also if the peer uses Graceful Restart, because the path does not operate.
3. It tries to connect again after the usual time. BGP does not wait for BFD.

These events are not failures, and the BGP session stays up:

- BFD on the peer never started. The peer possibly does not support BFD.
- The operator of the peer disabled BFD. The peer then sends the state `admin-down`.

If you disable BFD or stop the daemon, BloodyBGP sends the state `admin-down` to the peer.

## BFD and Graceful Restart

The BFD of BloodyBGP is a part of the daemon. If the daemon stops, BFD also stops. BloodyBGP tells this to the peer with the C bit, which is always 0. For this reason:

- A BFD failure does not stop a Graceful Restart that already started (RFC 5882, section 4.3.2).
- After its own planned restart, BloodyBGP sends no BFD packets until the BGP session is up or the old BFD session is no longer valid.

If the peer restarts, BFD usually finds this before the peer is back. BloodyBGP then removes the routes. Thus, use a detection time that is longer than the restart, or do not use BFD together with Graceful Restart.

## Show the state

`bldctl neighbor 10.0.0.2` shows these lines:

```text
  BFD:              up (remote=up, multihop=false, sends every 50 ms, detects a failure in 150 ms)
  BFD diagnostics:  local=none; remote=none
  BFD packets:      in=229 out=231
  BFD failures:     1 (last: control detection time expired)
```

| State | Meaning |
|---|---|
| `waiting` | There is no session. If there is an error, the line `BFD error` gives the cause |
| `down` | No answer from the peer, or a failure |
| `init` | The peer answers, but the session is not complete |
| `up` | The path operates |
| `admin-down` | The peer is disabled |

The HTTP API gives the same data in the field `bfd_session` of a peer. The gRPC API gives it in `state.bfd_state`. For Prometheus, refer to [Monitoring](monitoring.md).

## Problems

| Condition | Possible cause | Correction |
|---|---|---|
| The state stays `down` | BFD is not enabled on the peer | Enable BFD on the two routers |
| The state stays `down` | A firewall blocks UDP | Permit the ports 3784 and 4784 |
| The state stays `down` | Only one router uses multihop | Use the same type on the two routers |
| The metric for discarded packets increases with the reason `ttl` | There is a router between the peers | Use `bfd_multihop` |
| The metric increases with the reason `authentication` | The peer uses BFD authentication | Disable the authentication on the peer |
| `cannot open UDP port` | A different BFD program uses the port | Stop the other program |
| FRR stays `idle` after you disable BFD on BloodyBGP | FRR waits for BFD before it starts BGP | Disable BFD on FRR also |

## Limits

- BloodyBGP does not support the Echo function, BFD authentication, or its own Demand mode. It operates correctly with a peer that uses Demand mode.
- A BFD session belongs to one BGP peer. Two peers cannot use the same session.
- BloodyBGP does not decrease the packet rate if the network has too much traffic. If a session fails, it sends only one packet each second.
- The BFD packets do not have a special priority in the network (DSCP).

# Multihop and TTL security

Each IP packet has a time to live (TTL). Each router on the path decreases the TTL by 1. These two settings control the TTL of a BGP session.

| Condition | Setting |
|---|---|
| The external peer is on the same network | No setting is necessary |
| There are other routers between the two peers | `multihop_ttl` |
| You want protection against packets from other networks | `ttl_security` |

You cannot use the two settings together.

## Default behavior

- BloodyBGP sends packets with TTL 1 to an external peer. The peer must be on the same network.
- BloodyBGP does not change the TTL for an internal peer.
- A dynamic neighbor with an unknown AS number starts as an external peer. Refer to [Peer groups and dynamic neighbors](peer-groups.md#accept-all-as-numbers).

## Connect to a peer behind other routers

Set `multihop_ttl` to the maximum number of hops:

```sh
bldctl neighbor add 10.2.0.2 as 65002 --multihop 5
```

In the configuration file:

```json
{ "peer_ip": "10.2.0.2", "remote_as": 65002, "multihop_ttl": 5 }
```

Do the same on the other router.

## Use TTL security

TTL security (GTSM, RFC 5082) sends packets with TTL 255. It accepts only packets that have a high TTL. An attacker on a distant network cannot make such packets. BloodyBGP examines the start of the connection also.

> **Note:** TTL security operates only on Linux.

1. Calculate the minimum TTL. For a peer on the same network, use 255. For each router between the two peers, subtract 1.
2. Set the value on the two routers:

   ```sh
   bldctl neighbor update 10.0.0.2 --ttl-security 255
   ```

3. Make sure that the session becomes `established`:

   ```sh
   bldctl neighbor 10.0.0.2
   ```

If only one router uses TTL security, the session does not start.

## Remove the settings

```sh
bldctl neighbor update 10.0.0.2 --no-multihop
bldctl neighbor update 10.0.0.2 --no-ttl-security
```

A change of these settings resets the session.

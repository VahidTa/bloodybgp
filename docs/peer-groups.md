# Peer groups and dynamic neighbors

A peer group gives the same settings to many peers. A dynamic neighbor is a peer that BloodyBGP adds when a router connects.

## Peer groups

### Add a group

1. Add the group:

   ```sh
   bldctl peer-group add edge as 65002 --hold 30 --max-prefix 1000
   ```

2. Add the peers. The AS number comes from the group:

   ```sh
   bldctl neighbor add 10.0.0.2 --peer-group edge
   bldctl neighbor add 10.0.0.3 --peer-group edge --hold 90
   ```

In the configuration file:

```json
{
  "peer_groups": [
    { "name": "edge", "remote_as": 65002, "hold_time": 30, "max_prefixes": 1000 }
  ],
  "peers": [
    { "peer_ip": "10.0.0.2", "peer_group": "edge" },
    { "peer_ip": "10.0.0.3", "peer_group": "edge", "hold_time": 90 }
  ]
}
```

A group can have all [peer settings](configuration.md#peer-settings), but not `peer_ip`, `interface`, `admin_down`, or `peer_group`. Only `name` is mandatory.

### Which setting applies

BloodyBGP uses the first value that it finds:

1. the value that you gave to the peer
2. the value of the group
3. the default value

A value that you gave to the peer applies even if it is `0`, `false`, or empty. For example, `"hold_time": 0` on a peer disables the hold timer, although the group has 30.

> **Note:** The gRPC API cannot show if a client gave a value of zero. Thus, zero means "not given" there, as in GoBGP.

The configuration that BloodyBGP exports has the group, and only the settings that you gave to each peer.

### Change a group

```sh
bldctl peer-group update edge --hold 60
```

The change applies to all peers of the group that do not have their own value. BloodyBGP resets a session only if the change is necessary at the start of a session. The answer gives the number of sessions.

If the change is not correct for one peer of the group, nothing changes.

`bldctl` and the HTTP API can change a setting, but they cannot remove it from a group or a peer. To remove a setting:

1. Export the configuration.
2. Remove the setting from the file.
3. Reload the configuration.

### Move a peer to a different group

```sh
bldctl neighbor update 10.0.0.2 --peer-group core
```

The peer keeps its own settings. To remove the peer from its group, use an empty name: `--peer-group ""`. If the AS number came from the group, also give `as`.

### Remove a group

```sh
bldctl peer-group del edge
```

BloodyBGP refuses this command while a peer or a dynamic neighbor uses the group.

## Dynamic neighbors

BloodyBGP can accept connections from all addresses in a prefix. You do not configure each peer.

1. Add a group:

   ```sh
   bldctl peer-group add lab as 65010
   ```

2. Add the prefix:

   ```sh
   bldctl dynamic-neighbor add 10.1.0.0/16 peer-group lab
   ```

3. Configure BGP on the other routers. Use the address and the port of BloodyBGP.
4. Look at the peers:

   ```sh
   bldctl neighbor
   ```

In the configuration file:

```json
{
  "peer_groups": [{ "name": "lab", "remote_as": 65010 }],
  "dynamic_neighbors": [{ "prefix": "10.1.0.0/16", "peer_group": "lab" }]
}
```

### Operation

- If two prefixes contain an address, the longest prefix applies.
- A configured peer has priority over a prefix.
- BloodyBGP never starts a connection to a dynamic neighbor.
- BloodyBGP removes a dynamic neighbor approximately 5 seconds after the end of its session. If [Graceful Restart](graceful-restart.md) keeps its routes, BloodyBGP waits until the routes go.
- You can disable, enable, and reset a dynamic neighbor. A disabled dynamic neighbor stays until you enable it.
- To change the settings of a dynamic neighbor, change its group.
- If you remove a prefix with a command, the open sessions stay. If you remove it from the configuration file and reload, the sessions stop.
- An exported configuration contains the prefixes, but not the dynamic neighbors.
- A prefix cannot contain IPv6 link-local addresses.

### Accept all AS numbers

If the group has no `remote_as`, BloodyBGP accepts all AS numbers. The OPEN message of the router then shows if the peer is internal or external.

- AS 0 is never permitted (RFC 7607).
- While Graceful Restart keeps the routes of a peer, only the same AS number can come back.
- Before the OPEN message, BloodyBGP sends packets with TTL 1, as for an external peer. An internal router that is more than one hop away can connect. If it waits for the OPEN message of BloodyBGP first, set `multihop_ttl` in the group.

> **Caution:** A group without `remote_as` and without a password accepts each router in the prefix. Use import policies, and a small prefix.

### Limits against attacks

- BloodyBGP has a maximum of 100 dynamic neighbors at the same time. It closes the subsequent connections and writes one message.
- A dynamic neighbor has 15 seconds for each step of the session start. BloodyBGP then closes the connection.

To change the maximum, set `max_dynamic_neighbors` in the `global` section of the configuration file and reload. `0` is no limit.

### Passwords

If the group has a [password](tcp-md5.md), the Linux kernel examines the signature of each segment from the prefix. A router without the password cannot connect.

The password of a prefix also applies to other peers with an address in this prefix, if they do not have their own password. Thus, do not put a peer without a password into such a prefix.

[TTL security](multihop-ttl.md#use-ttl-security) also applies to dynamic neighbors. The peers of the group can then be only at the distance that you permit.

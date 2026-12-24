# bldctl commands

`bldctl` controls a BloodyBGP daemon from the command line. It uses the HTTP API.

```sh
bldctl [options] <command>
```

## Options

| Option or variable | Function |
|---|---|
| `-u`, `--host` | Address of the HTTP API. The default is `http://127.0.0.1:8080` |
| `-j`, `--json` | Show the answer as JSON |
| `-h`, `--help` | Show all commands |
| `-v`, `--version` | Show the version |
| `BLDCTL_ADDR` | Address of the HTTP API |
| `BLDCTL_TOKEN_FILE` | File that contains the API token |
| `BLDCTL_TOKEN` | The API token |

To give an IPv6 address with a port, use square brackets: `-u [::1]:8080`.

The exit code is 0 if the command is successful. It is 1 if the daemon gives an error, and 2 if the command is not correct.

## Status

| Command | Function |
|---|---|
| `health` | Show if the daemon operates |
| `global` | Show the AS number, the router ID, and the number of peers and routes |
| `metrics` | Show the Prometheus metrics |

## Peers

| Command | Function |
|---|---|
| `neighbor` | Show all peers |
| `neighbor <ip>` | Show one peer |
| `neighbor add <ip> as <asn> [options]` | Add a peer |
| `neighbor update <ip> [options]` | Change some settings of a peer |
| `neighbor del <ip>` | Remove a peer |
| `neighbor <ip> enable` | Enable a peer |
| `neighbor <ip> disable` | Disable a peer. It stays disabled until you enable it |
| `neighbor <ip> reset` | Stop the session and start it again |
| `neighbor <ip> softreset` | Ask the peer to send its routes again. The session stays up |
| `neighbor <ip> adj-in [-a <family>]` | Show the routes from the peer |
| `neighbor <ip> adj-out [-a <family>]` | Show the routes that the daemon sends to the peer |

### Options for a peer

| `neighbor add` and `neighbor update` | Only `neighbor update` | Setting |
|---|---|---|
| `as <asn>` | | AS number |
| `--port <port>` | | BGP port of the peer |
| `--hold <seconds>` | | Hold time |
| `--active` | `--passive` | Start the connection, or wait for it |
| `--rr-client` | `--no-rr-client` | Route reflector client |
| `--gr` | `--no-gr` | Graceful Restart |
| `--gr-time <seconds>` | | Restart time |
| `--add-path-send` | `--no-add-path-send` | Send more than one path |
| `--add-path-recv` | `--no-add-path-recv` | Receive more than one path |
| `--max-prefix <number>` | | Maximum number of prefixes |
| `--desc <text>` | | Description |
| `--families <list>` | `--no-families` | More address families, with commas between them |
| `--no-flowspec-validation` | `--flowspec-validation` | Flowspec validation |
| `--prefix-sid` | `--no-prefix-sid` | Prefix-SID attribute with an external peer |
| `--next-hop unchanged` or `self` | | Next hop of VPN, EVPN, and BGP-LS routes |
| `--password-file <file>` | `--no-password` | TCP MD5 password |
| `--multihop <ttl>` | `--no-multihop` | Refer to [Multihop and TTL security](multihop-ttl.md) |
| `--ttl-security <ttl>` | `--no-ttl-security` | Refer to [Multihop and TTL security](multihop-ttl.md) |
| | `--import <list>`, `--no-import` | Import policies |
| | `--export <list>`, `--no-export` | Export policies |
| | `--default-import accept` or `reject` | Default action for import |
| | `--default-export accept` or `reject` | Default action for export |

> **Note:** `neighbor add --gr-time` also enables Graceful Restart. `neighbor update --gr-time` changes only the time.

### Change a peer

`neighbor update` changes only the settings that you give. All other settings stay the same, and this includes the password.

1. Change the settings:

   ```sh
   bldctl neighbor update 10.0.0.2 --desc "edge router" --max-prefix 1000
   ```

2. Read the answer. It tells you if the change reset the session.

Some settings are part of the start of a session. A change of these settings resets the session. Refer to the [peer settings](configuration.md#peer-settings).

If one setting is not correct, `bldctl` changes nothing.

## Routes

| Command | Function |
|---|---|
| `global rib` | Show the best routes |
| `global rib -a ipv4` or `ipv6` | Show the best routes of one family |
| `global rib <prefix>` | Show one prefix |
| `global rib add <prefix> nexthop <ip> [options]` | Add a route |
| `global rib del <prefix>` | Remove a route that you added |

| Option for `global rib add` | Example |
|---|---|
| `--origin` | `--origin igp` |
| `--local-pref` | `--local-pref 200` |
| `--med` | `--med 50` |
| `--community` | `--community 65001:100` |
| `--ext-community` | `--ext-community rt:65001:100` |
| `--large-community` | `--large-community 65001:1:2` |

For VPN, EVPN, flowspec, and BGP-LS routes, refer to [Address families](address-families.md).

## VRFs

| Command | Function |
|---|---|
| `vrf` | Show the VRFs |
| `vrf add <name> [id <table>] rd <rd> [rt import\|export\|both <rt>...]` | Add a VRF |
| `vrf del <name>` | Remove a VRF and the routes that you added to it |
| `vrf <name> rib` | Show the best routes of a VRF |
| `vrf <name> rib add <prefix> [nexthop <ip>] [options]` | Add a route to a VRF |
| `vrf <name> rib del <prefix>` | Remove a route that you added |

Refer to [VRFs](vrf.md).

## Policies

| Command | Function |
|---|---|
| `policy prefix` | Show the prefix sets |
| `policy prefix add <name> <prefix> [<min>..<max>]` | Add a prefix set |
| `policy prefix del <name>` | Remove a prefix set |
| `policy` | Show the policies |
| `policy add <name> --stmt <name> [options]` | Add a policy with one statement |
| `policy del <name>` | Remove a policy |
| `policy assign <ip> [options]` | Replace the policies of a peer |

Refer to [Route policies](route-policies.md) for the options and for examples.

## RPKI

| Command | Function |
|---|---|
| `rpki roa [-a <family>]` | Show the ROAs |
| `rpki roa add <prefix> <asn> [--max-len <length>]` | Add a ROA |
| `rpki roa del <prefix> <asn> [--max-len <length>]` | Remove a ROA |
| `rpki rtr` | Show the RPKI caches |
| `rpki rtr add <ip> [--port <port>]` | Add an RPKI cache |
| `rpki rtr del <ip>` | Remove an RPKI cache |
| `rpki validate <prefix> <asn>` | Examine a prefix and an AS number |

## BMP

| Command | Function |
|---|---|
| `bmp` | Show the BMP collectors |
| `bmp add <ip> [--port <port>] [--policy <policy>]` | Add a collector |
| `bmp del <ip>` | Remove a collector |

The policy is `pre`, `post`, or `both`. Refer to [Monitoring](monitoring.md#bmp).

## System routes

| Command | Function |
|---|---|
| `kernel` | Show the status, the next hops, and the VRFs |
| `kernel routes` | Show the installed and the refused routes |
| `kernel enable [--metric <n>] [--redistribute <types>]` | Install routes in the kernel. The types are a list with commas, or `none` |
| `kernel disable` | Remove the installed routes and stop |

Refer to [System routes](system-routes.md).

## Configuration

| Command | Function |
|---|---|
| `config show` | Show the configuration as JSON |
| `config reload` | Load the configuration file again |
| `config reload <file>` | Send a file from your computer to the daemon |

# Route policies

A policy accepts, changes, or rejects routes.

- An **import policy** examines the routes that a peer sends.
- An **export policy** examines the routes that BloodyBGP sends to a peer.

## Structure

A policy has one or more statements. A statement has three parts:

| Part | Function |
|---|---|
| Conditions | Tell which routes the statement applies to |
| Actions | Change the attributes of the route |
| Disposition | Tells what to do next |

## How a policy operates

BloodyBGP examines the statements in sequence.

1. If all conditions of a statement agree with the route, the statement applies.
2. BloodyBGP does the actions of the statement.
3. BloodyBGP then uses the disposition:
   - `accept`: accept the route and stop.
   - `reject`: reject the route and stop.
   - `pass`: continue with the next statement.

A statement without conditions applies to all routes. If no statement accepts or rejects the route, BloodyBGP uses the default action.

A peer can have more than one policy. BloodyBGP examines them in the sequence that you give.

> **Note:** If BloodyBGP cannot find a policy that a peer uses, it rejects all routes for that peer.

## Make a policy with bldctl

1. Make a prefix set:

   ```sh
   bldctl policy prefix add private 10.0.0.0/8 8..32
   ```

2. Make a policy:

   ```sh
   bldctl policy add edge-in --stmt drop-private --prefix-set private --action reject
   ```

3. Assign the policy to a peer:

   ```sh
   bldctl policy assign 10.0.0.2 --import edge-in
   ```

4. Make sure that the policy is correct:

   ```sh
   bldctl policy
   ```

You can make only one statement in a policy with `bldctl`. To make a policy with more statements, use the configuration file or the HTTP API.

> **Caution:** `bldctl policy assign` replaces all policies and default actions of the peer. Give all the policies in each command.

## Make a policy in the configuration file

This example does two things. It rejects private prefixes, and it gives a higher preference to routes with the community `65002:100`.

```json
{
  "prefix_sets": [
    {
      "name": "private",
      "v4": [{ "prefix": "10.0.0.0/8", "min_len": 8, "max_len": 32 }],
      "v6": [{ "prefix": "fc00::/7", "min_len": 7, "max_len": 128 }]
    }
  ],
  "policies": [
    {
      "name": "edge-in",
      "statements": [
        {
          "name": "drop-private",
          "conditions": [{ "kind": "prefix_set", "prefix_set": "private" }],
          "disposition": "reject"
        },
        {
          "name": "prefer-customer",
          "conditions": [{ "kind": "community", "communities": ["65002:100"] }],
          "actions": { "local_pref": 250 },
          "disposition": "accept"
        }
      ]
    }
  ]
}
```

To use the policy, add its name to `import_policies` or `export_policies` of the peer.

## Prefix sets

A prefix set is a list of prefixes. Each entry has these fields:

| Field | Meaning |
|---|---|
| `prefix` | The prefix that contains the route |
| `min_len` | The minimum prefix length of the route |
| `max_len` | The maximum prefix length of the route |

For example, `10.0.0.0/8` with `min_len` 24 and `max_len` 24 agrees with `10.1.2.0/24`. It does not agree with `10.1.0.0/16`.

## Conditions

| `kind` | Field | Applies when |
|---|---|---|
| `prefix_set` | `prefix_set`, `option` | the prefix is in the set |
| `neighbor` | `neighbor` | the peer has this IPv4 address, in all VRFs |
| `family` | `family` | the route is in this address family |
| `as_contains` | `asn` | the AS path contains the AS number |
| `as_leftmost` | `asn` | the first AS number in the path is this number |
| `as_origin` | `asn` | the last AS number in the path is this number |
| `as_only` | `asn` | the path contains only this AS number |
| `as_min_len` | `length` | the AS path has this length or more |
| `as_max_len` | `length` | the AS path has this length or less |
| `community` | `communities`, `option` | the route has the communities |
| `ext_community` | `communities`, `option` | the route has the extended communities |
| `large_community` | `communities`, `option` | the route has the large communities |
| `local_pref` | `local_pref` | LOCAL_PREF is equal to this value |
| `med` | `med` | MED is equal to this value |
| `origin` | `origin` | the origin is `igp`, `egp`, or `incomplete` |
| `rpki` | `rpki` | the RPKI state is `valid`, `invalid`, or `not-found` |

The field `option` has three values:

| Value | Applies when |
|---|---|
| `any` (default) | the route agrees with a minimum of one value in the list |
| `all` | the route agrees with all values in the list |
| `invert` | the route agrees with no value in the list |

## Actions

| Field | Function |
|---|---|
| `local_pref` | Set LOCAL_PREF |
| `med_set` | Set MED |
| `med_add` | Add a number to MED. A negative number decreases MED. |
| `origin` | Set the origin |
| `as_prepend_asn` | Add this AS number to the start of the AS path |
| `as_prepend_count` | How many times to add the AS number (default 1) |
| `communities` | Add, remove, or replace communities |
| `next_hop` | Set the next hop (IPv4 or IPv6). An IPv4 route with an IPv6 next hop goes only to peers that [accept it](unnumbered.md#ipv4-routes-with-an-ipv6-next-hop). An IPv6 route does not use an IPv4 next hop |

Each entry in `communities` has a `kind` and a list. The `kind` is `add`, `remove`, or `replace`:

```json
{ "communities": [{ "kind": "add", "communities": ["65001:999"] }] }
```

## Community formats

| Type | Format | Example |
|---|---|---|
| Community | `AS:value` | `65001:100` |
| Extended community | `rt:AS:value` or `ro:AS:value` | `rt:65001:100` |
| Extended community | 16 hexadecimal digits after `0x` | `0x0002fde900000064` |
| Large community | `AS:value:value` | `65001:1:2` |

## Default action

Each peer has a default action for import and for export. The initial value is `accept`.

To reject all routes that no statement accepts, set the default action to `reject`:

```sh
bldctl policy assign 10.0.0.2 --import edge-in --default-import reject
```

## Global policies

The configuration file can have global policies:

| Field | Function |
|---|---|
| `global_import_policies` | Import policies for peers without their own import policy |
| `global_export_policies` | Export policies for peers without their own export policy |
| `default_import_accept` | Global default action for import |
| `default_export_accept` | Global default action for export |

A peer uses the global policy only if it has no policy and its default action is `accept`.

## Changes to a policy

When you change a policy, BloodyBGP applies it to the routes again:

- For an import policy, BloodyBGP uses the received routes if it [keeps them](#received-routes). If not, it asks the peer to send its routes again.
- For an export policy, BloodyBGP sends new routes and withdraws the routes that the policy rejects.

The session stays up.

## Received routes

RFC 4271, section 3, gives two methods to apply a new import policy: keep the received routes, or use Route Refresh (RFC 2918). BloodyBGP uses the two methods:

| Peer | Method |
|---|---|
| The import policy has an `rpki` condition | Keep the received routes. Refer to [Changes of the ROAs](rpki.md#changes-of-the-roas) |
| The peer does not support Route Refresh | Keep the received routes |
| All other peers | Route Refresh. This uses less memory |

These rules apply to the kept routes:

- BloodyBGP also keeps the routes that the policy rejects.
- The kept routes use more memory. The quantity is approximately equal to the memory for the routes of the peer.
- `max_prefixes` includes the rejected routes.
- After a restart of a peer, there can be old routes that BloodyBGP did not keep as received. A new policy applies to them when the peer sends them again. At End-of-RIB, BloodyBGP removes the other old routes.
- If you assign the first policy with an `rpki` condition during a session, BloodyBGP asks the peer one time for its routes.
- BloodyBGP keeps only IPv4 and IPv6 unicast routes. If a peer with other families does not support Route Refresh, reset the session to apply a new import policy.

# RPKI origin validation

RPKI origin validation tells you if an AS is permitted to announce a prefix. It helps to prevent incorrect routes and stolen prefixes.

## States

BloodyBGP compares each unicast route with a list of route origin authorizations (ROAs). The result is one of these states:

| State | Meaning |
|---|---|
| `valid` | A ROA permits this AS to announce the prefix |
| `invalid` | A ROA contains the prefix, but no ROA permits this AS or this prefix length |
| `not-found` | No ROA contains the prefix |

> **Caution:** BloodyBGP does not reject invalid routes automatically. You must make a policy.

## Get ROAs from a cache

An RPKI cache is a server that supplies ROAs. It uses the RTR protocol (RFC 8210). Routinator and rpki-client with StayRTR are examples of cache software.

1. Add the cache:

   ```sh
   bldctl rpki rtr add 192.0.2.10 --port 3323
   ```

2. Make sure that BloodyBGP received the ROAs:

   ```sh
   bldctl rpki rtr
   bldctl rpki roa
   ```

In the configuration file, use `rtr_servers`:

```json
{ "rtr_servers": [{ "address": "192.0.2.10", "port": 3323 }] }
```

The connection to the cache is not encrypted. Put the cache in a network that you trust.

## Add a ROA manually

A manual ROA is useful for a test or for a local exception.

1. Add the ROA:

   ```sh
   bldctl rpki roa add 203.0.113.0/24 65001 --max-len 24
   ```

2. Examine a prefix and an AS number:

   ```sh
   bldctl rpki validate 203.0.113.0/24 65001
   ```

The result is `valid`. If you use AS 65002, the result is `invalid`.

## Reject invalid routes

1. Make the policy:

   ```sh
   bldctl policy add rpki-in --stmt drop-invalid --rpki invalid --action reject
   ```

2. Assign the policy to each external peer:

   ```sh
   bldctl policy assign 10.0.0.2 --import rpki-in
   ```

When the ROAs change, BloodyBGP validates the routes again. It also asks the applicable peers to send their routes again.

## Monitor the validation

`bldctl global rib` shows the state in the first column:

| Letter | State |
|---|---|
| `V` | valid |
| `I` | invalid |
| `N` | not found |

The metric `bloodybgp_rpki_routes` gives the number of routes in each state. Refer to [Monitoring](monitoring.md).

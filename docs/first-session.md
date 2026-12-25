# First BGP session

In this procedure, you start two routers on one computer. Router A sends a route to router B. Then you use a policy to block the route.

You must first [install BloodyBGP](installation.md).

## Make the configuration files

1. Make a file with the name `router-a.json`:

   ```json
   {
     "global": { "local_as": 65001, "router_id": "1.1.1.1", "bgp_port": 1790, "http_port": 8080 },
     "peers": [
       { "peer_ip": "127.0.0.1", "remote_as": 65002, "peer_port": 1791, "passive": true }
     ]
   }
   ```

2. Make a file with the name `router-b.json`:

   ```json
   {
     "global": { "local_as": 65002, "router_id": "2.2.2.2", "bgp_port": 1791, "http_port": 8081, "grpc_port": 50052 },
     "peers": [
       { "peer_ip": "127.0.0.1", "remote_as": 65001, "peer_port": 1790, "passive": false }
     ]
   }
   ```

Router A has AS number 65001. It waits for a connection because `passive` is `true`. Router B has AS number 65002. It starts the connection because `passive` is `false`.

Each router must have different ports because the two routers are on the same computer. The usual BGP port is 179, but it needs administrator permissions. Thus, this example uses ports 1790 and 1791.

## Start the routers

1. In terminal 1, start router A:

   ```sh
   ./bloodybgp --config router-a.json
   ```

2. In terminal 2, start router B:

   ```sh
   ./bloodybgp --config router-b.json
   ```

3. In terminal 3, show the peers of router A:

   ```sh
   ./bldctl neighbor
   ```

The state must be `established`. If it is not, wait 10 seconds and do step 3 again.

## Send a route

1. Add a route to router A:

   ```sh
   ./bldctl global rib add 203.0.113.0/24 nexthop 192.0.2.1 --community 65001:100
   ```

2. Show the routes of router B:

   ```sh
   ./bldctl -u 127.0.0.1:8081 global rib
   ```

Router B shows the prefix `203.0.113.0/24`. The AS path is `65001` because the route came through router A.

The option `-u` gives the address of the HTTP API. Router B uses port 8081.

## Block the route with a policy

1. Make a prefix set on router B:

   ```sh
   ./bldctl -u 127.0.0.1:8081 policy prefix add documentation 203.0.113.0/24 24..24
   ```

2. Make a policy that rejects this prefix set:

   ```sh
   ./bldctl -u 127.0.0.1:8081 policy add block-documentation \
     --stmt drop --prefix-set documentation --action reject
   ```

3. Assign the policy to the peer:

   ```sh
   ./bldctl -u 127.0.0.1:8081 policy assign 127.0.0.1 --import block-documentation
   ```

4. Show the routes of router B again:

   ```sh
   ./bldctl -u 127.0.0.1:8081 global rib
   ```

The table is empty. Router B asked router A to send its routes again, and the policy rejected the route.

## Remove the policy

1. Assign no policies to the peer:

   ```sh
   ./bldctl -u 127.0.0.1:8081 policy assign 127.0.0.1
   ```

2. Show the routes of router B. The route is in the table again.

## Stop the routers

Push **Ctrl+C** in terminal 1 and in terminal 2.

## Next steps

- [Route policies](route-policies.md) gives all conditions and actions.
- [RPKI origin validation](rpki.md) tells you how to reject incorrect routes.
- [Troubleshooting](troubleshooting.md) helps you if a session does not start.

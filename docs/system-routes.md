# System routes

BloodyBGP can exchange routes with the Linux kernel:

- It installs the best BGP routes in the kernel. Then the computer forwards traffic with them.
- It examines if the next hop of each route is reachable.
- It can announce routes of the kernel to the peers.

This function is disabled by default. It operates only on Linux.

## Enable the function

1. Give the daemon the permission to change routes. Use one of these alternatives:
   - Start the daemon as `root`.
   - Give the program the capability `CAP_NET_ADMIN`. The other capability is for port 179:

     ```sh
     sudo setcap cap_net_bind_service,cap_net_admin+ep ./bloodybgp
     ```

2. Permit Linux to forward traffic:

   ```sh
   sudo sysctl -w net.ipv4.ip_forward=1 net.ipv6.conf.all.forwarding=1
   ```

3. Enable the function in the configuration file:

   ```json
   { "kernel": { "enabled": true } }
   ```

4. Start the daemon, or reload the configuration.
5. Make sure that the status is `active`:

   ```sh
   bldctl kernel
   ```

You can also use `bldctl kernel enable`, or set the environment variable `BLOODYBGP_KERNEL_ROUTES` to `true`.

| Field | Default | Function |
|---|---|---|
| `enabled` | `false` | Enable the function |
| `metric` | `20` | Metric of the installed routes. Linux prefers a lower metric |
| `redistribute` | none | Types of kernel routes to announce |

> **Caution:** Do not operate a second BGP daemon that installs routes on the same computer. The two daemons remove the routes of each other.

## Installed routes

To show the routes, use one of these commands:

```sh
bldctl kernel routes
ip route show proto bgp
```

- BloodyBGP installs the best route of each prefix. It does not install the routes that you added or that came from the kernel.
- The routes have the protocol number 186 (`bgp`) and are in the main table. The routes of a VRF are in the table of the VRF.
- BloodyBGP never replaces a route to a connected network, or a route of a different protocol with the same metric. `bldctl kernel routes` shows the cause.
- If a different program removes an installed route, BloodyBGP installs it again.
- If the daemon stops, it removes its routes. With [`graceful_restart`](graceful-restart.md), the routes stay, and the traffic continues during the restart.
- After a failure of the daemon, the routes stay in the kernel. The subsequent start uses the correct routes again and removes the others.

## Next hops

A BGP route is only usable if its next hop is reachable (RFC 4271, section 9.1.2). When this function is active, BloodyBGP compares each next hop with the kernel routes of other protocols:

- The most specific route to the next hop applies. A default route is also permitted.
- BloodyBGP does not select or announce a route with an unreachable next hop. When the next hop is reachable again, BloodyBGP selects the route again.
- An address of this computer cannot be a next hop.
- The next hop can be on a different network. Then BloodyBGP installs the route with the address of the subsequent router.
- BGP routes do not make a next hop reachable. Use a static route or a different routing protocol.

`bldctl kernel` shows each next hop. The rules apply to IPv4 and IPv6 unicast routes and to L3VPN routes.

> **Note:** If the function is disabled, BloodyBGP does not examine if the next hops are reachable.

## Announce kernel routes

```json
{ "kernel": { "enabled": true, "redistribute": ["connect", "static"] } }
```

Or:

```sh
bldctl kernel enable --redistribute connect,static
```

| Type | Routes |
|---|---|
| `connect` | The networks of the interface addresses |
| `static` | Routes that you added with `ip route` or with FRR |
| `dhcp`, `ospf`, `isis`, `rip`, `eigrp`, `babel`, `bird` | Routes of this protocol or program |

- Only routes in the main table apply. Link-local and loopback addresses do not apply.
- Interfaces in a VRF and the VRF devices do not apply.
- The metric of the kernel route becomes the MED.
- The next hop of a directly connected network is the address of the session (RFC 4271, section 5.1.3). `bldctl global rib` shows it as `0.0.0.0` or `::`.
- For a route with a gateway, internal peers get the gateway as the next hop. External peers get the address of the session.
- A route that you added for the same prefix has priority.
- To stop, use `--redistribute none`.

> **Caution:** This announces the routes to all peers. Use an export policy to select the routes.

## VRFs

A [VRF](vrf.md) with an `id` gets its own kernel table. The traffic between the routers has an MPLS label.

1. Load the kernel modules and permit MPLS labels:

   ```sh
   sudo modprobe -a vrf mpls_router mpls_iptunnel
   sudo sysctl -w net.mpls.platform_labels=1048575
   ```

2. Permit MPLS traffic on each interface to the other routers:

   ```sh
   sudo sysctl -w net.mpls.conf.eth0.input=1
   ```

3. Add the VRF with an `id`:

   ```sh
   bldctl vrf add red id 100 rd 65001:1 rt both 65001:100
   ```

4. Connect the interface of the customer to the VRF:

   ```sh
   sudo ip link set eth1 master red
   ```

BloodyBGP does these steps for you:

- It creates the VRF device with the name of the VRF. If a VRF device with this name and table exists, BloodyBGP uses it.
- Before it creates the device, it adds a route that rejects all traffic without a different route. Thus, no traffic goes from the VRF into the main table.
- It installs the L3VPN routes with the label of the other router.
- It sends the received traffic with the label of the VRF to the VRF device.
- It installs the routes from the [peers in the VRF](vrf.md#connect-a-customer-router) without a label.
- When you remove the VRF, it removes the device, but only if the same process created it.
- If Linux cannot remove the device, the route that rejects traffic stays. BloodyBGP tries again after 5 seconds.
- When you change the `id` of the VRF, it removes the device and creates it again. Then you must do step 4 again.
- When the daemon stops, the device stays, because the interfaces of customers are connected to it.

> **Caution:** When a VRF device is removed, Linux moves its interfaces to the main table. The traffic of the customer then uses the main table. This occurs when you remove a VRF, or change its name or `id`. Before the change, set each interface of the customer to down:
>
> ```sh
> sudo ip link set eth1 down
> ```
>
> After the change, connect the interface to the new VRF, and set it to up:
>
> ```sh
> sudo ip link set eth1 master red
> sudo ip link set eth1 up
> ```
>
> Linux removes the IPv6 addresses of an interface during these steps. Add them again.

If the other router is not directly connected, the kernel route to it must have a label. Without this label, a router between the two cannot forward the traffic (RFC 4364). BloodyBGP does not install the route and shows the cause.

`bldctl kernel` shows each VRF and its errors.

## Limits

- BloodyBGP installs one next hop for each prefix. It does not distribute the traffic between more than one path.
- If the kernel refuses to remove a route, BloodyBGP tries again after 5 seconds.
- The metric to the next hop is not part of the route selection.
- IPv6 routes in a VRF need an IPv6 next hop. Linux cannot send them through an IPv4 router.
- BloodyBGP does not use the Zebra protocol of FRR.
- EVPN and flowspec routes are not installed.

## Differences from GoBGP and RustyBGP

| Subject | GoBGP and RustyBGP | BloodyBGP | Cause |
|---|---|---|---|
| Path to the kernel | GoBGP uses FRR. RustyBGP uses netlink | Netlink | No other program is necessary |
| Metric | RustyBGP uses the MED | Always the same value | A MED of 0 can replace a static route |
| More than one path | RustyBGP installs all equal paths | One path | Not supported |
| VRF routes | RustyBGP installs them without a label | With the label | RFC 4364 |
| Empty `redistribute` list | RustyBGP announces all kernel routes | Nothing | Safety. GoBGP does the same |

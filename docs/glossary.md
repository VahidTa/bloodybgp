# Glossary

| Name | Meaning |
|---|---|
| ADD-PATH | A BGP extension that sends more than one path for a prefix (RFC 7911) |
| Adj-RIB-In | The table of routes from one peer |
| Adj-RIB-Out | The table of routes to one peer |
| AFI, SAFI | Two numbers that identify an address family |
| API | An interface that other programs use to control the daemon |
| AS | Autonomous system. A network that one organization controls |
| AS path | The list of AS numbers that a route went through |
| Attribute | Data that BGP attaches to a route |
| BFD | Bidirectional Forwarding Detection. Finds a failure of a path fast (RFC 5880) |
| BGP | Border Gateway Protocol (RFC 4271) |
| BGP-LS | BGP Link-State. Sends the network topology in BGP (RFC 9552) |
| BMP | BGP Monitoring Protocol (RFC 7854) |
| Cache | A server that supplies RPKI data |
| Community | A label on a route (RFC 1997) |
| Daemon | A program that runs in the background. In this documentation, the `bloodybgp` program |
| eBGP | BGP between two different autonomous systems |
| End-of-RIB | A message that tells that the first transmission of routes is complete |
| EVPN | Ethernet VPN (RFC 7432) |
| Export | The direction from BloodyBGP to a peer |
| Flowspec | Traffic filter rules in BGP (RFC 8955) |
| Graceful Restart | A function that keeps routes while a session starts again (RFC 4724) |
| Hard Reset | A message that ends a session and removes the routes, although Graceful Restart applies (RFC 8538) |
| gRPC | A protocol for remote procedure calls |
| Hold time | The maximum time between two messages from a peer |
| iBGP | BGP in one autonomous system |
| Import | The direction from a peer to BloodyBGP |
| L3VPN | Layer 3 VPN routes in BGP (RFC 4364) |
| Loc-RIB | The table of the best routes |
| LOCAL_PREF | The preference of a route in one AS. A higher value is better |
| MED | A value that an AS sends to show its preferred entry. A lower value is better |
| Next hop | The address of the router that receives the traffic for a route |
| Peer | A router that has a BGP session with BloodyBGP. The same as *neighbor* |
| Policy | Rules that accept, change, or reject routes |
| Prefix | A block of IP addresses, for example `203.0.113.0/24` |
| Prefix set | A list of prefixes with a name |
| ROA | Route origin authorization. A record that permits an AS to announce a prefix |
| Route reflector | A router that sends routes between internal peers (RFC 4456) |
| Route Refresh | A message that asks a peer to send its routes again (RFC 2918) |
| Route server | A router that sends routes between external peers at an internet exchange (RFC 7947) |
| Router ID | A 4-byte number that identifies a router. It has the format of an IPv4 address |
| RPKI | Resource Public Key Infrastructure |
| RTR | The protocol between a router and an RPKI cache (RFC 8210) |
| TCP MD5 | A signature on each TCP segment of a session (RFC 2385) |
| Token | A secret text that gives access to the API |
| TTL | Time to live. The maximum number of routers that a packet can go through |
| VRF | VPN routing and forwarding. A routing table for one customer (RFC 4364) |

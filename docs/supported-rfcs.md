# Supported RFCs

This page lists the RFCs that BloodyBGP obeys. Each number is a link to the text of the RFC. The column "Limits" tells you which parts are not supported.

For the RFCs without support, and for the differences from GoBGP and RustyBGP, refer to [RFC differences](rfc-support.md).

## BGP protocol

| RFC | Title | Limits |
|---|---|---|
| [4271](https://www.rfc-editor.org/rfc/rfc4271) | A Border Gateway Protocol 4 (BGP-4) | No route aggregation. Reachable next hops only with [system routes](system-routes.md#next-hops) |
| [5492](https://www.rfc-editor.org/rfc/rfc5492) | Capabilities Advertisement with BGP-4 | |
| [6793](https://www.rfc-editor.org/rfc/rfc6793) | BGP Support for Four-Octet Autonomous System (AS) Number Space | |
| [6286](https://www.rfc-editor.org/rfc/rfc6286) | Autonomous-System-Wide Unique BGP Identifier for BGP-4 | |
| [2918](https://www.rfc-editor.org/rfc/rfc2918) | Route Refresh Capability for BGP-4 | |
| [4456](https://www.rfc-editor.org/rfc/rfc4456) | BGP Route Reflection: An Alternative to Full Mesh Internal BGP (IBGP) | The cluster ID is always the router ID |
| [4724](https://www.rfc-editor.org/rfc/rfc4724) | Graceful Restart Mechanism for BGP | Refer to [Graceful Restart](graceful-restart.md#limits) |
| [8538](https://www.rfc-editor.org/rfc/rfc8538) | Notification Message Support for BGP Graceful Restart | [Disabled by default](graceful-restart.md#after-a-notification-message) |
| [9494](https://www.rfc-editor.org/rfc/rfc9494) | Long-Lived Graceful Restart for BGP | [Disabled by default](graceful-restart.md#long-lived-graceful-restart). Without the optional procedures of sections 4.6 and 4.7 |
| [7911](https://www.rfc-editor.org/rfc/rfc7911) | Advertisement of Multiple Paths in BGP | Only IPv4 unicast and IPv6 unicast |
| [7947](https://www.rfc-editor.org/rfc/rfc7947) | Internet Exchange BGP Route Server | Refer to [Route server](route-server.md) |
| [8212](https://www.rfc-editor.org/rfc/rfc8212) | Default External BGP (EBGP) Route Propagation Behavior without Policies | [Disabled by default](configuration.md#require-policies-for-external-peers) |

## Errors

| RFC | Title | Limits |
|---|---|---|
| [7606](https://www.rfc-editor.org/rfc/rfc7606) | Revised Error Handling for BGP UPDATE Messages | |
| [7607](https://www.rfc-editor.org/rfc/rfc7607) | Codification of AS 0 Processing | |
| [4486](https://www.rfc-editor.org/rfc/rfc4486) | Subcodes for BGP Cease Notification Message | |
| [6608](https://www.rfc-editor.org/rfc/rfc6608) | Subcodes for BGP Finite State Machine Error | |

## Failure detection

| RFC | Title | Limits |
|---|---|---|
| [5880](https://www.rfc-editor.org/rfc/rfc5880) | Bidirectional Forwarding Detection (BFD) | Asynchronous mode only. Refer to [BFD](bfd.md#limits) |
| [5881](https://www.rfc-editor.org/rfc/rfc5881) | Bidirectional Forwarding Detection (BFD) for IPv4 and IPv6 (Single Hop) | No Echo function |
| [5882](https://www.rfc-editor.org/rfc/rfc5882) | Generic Application of Bidirectional Forwarding Detection (BFD) | Only for BGP peers |
| [5883](https://www.rfc-editor.org/rfc/rfc5883) | Bidirectional Forwarding Detection (BFD) for Multihop Paths | No authentication |
| [9384](https://www.rfc-editor.org/rfc/rfc9384) | A BGP Cease NOTIFICATION Subcode for Bidirectional Forwarding Detection (BFD) | |

## IPv6

| RFC | Title | Limits |
|---|---|---|
| [4760](https://www.rfc-editor.org/rfc/rfc4760) | Multiprotocol Extensions for BGP-4 | |
| [2545](https://www.rfc-editor.org/rfc/rfc2545) | Use of BGP-4 Multiprotocol Extensions for IPv6 Inter-Domain Routing | Link-local next hops only for [unnumbered peers](unnumbered.md) |
| [8950](https://www.rfc-editor.org/rfc/rfc8950) | Advertising IPv4 Network Layer Reachability Information (NLRI) with an IPv6 Next Hop | Only IPv4 unicast. Refer to [IPv4 routes with an IPv6 next hop](unnumbered.md#ipv4-routes-with-an-ipv6-next-hop) |
| [5952](https://www.rfc-editor.org/rfc/rfc5952) | A Recommendation for IPv6 Address Text Representation | |

## Communities

| RFC | Title | Limits |
|---|---|---|
| [1997](https://www.rfc-editor.org/rfc/rfc1997) | BGP Communities Attribute | |
| [4360](https://www.rfc-editor.org/rfc/rfc4360) | BGP Extended Communities Attribute | |
| [5668](https://www.rfc-editor.org/rfc/rfc5668) | 4-Octet AS Specific BGP Extended Community | |
| [5701](https://www.rfc-editor.org/rfc/rfc5701) | IPv6 Address Specific BGP Extended Community Attribute | Not used to import routes into a VRF |
| [7153](https://www.rfc-editor.org/rfc/rfc7153) | IANA Registries for BGP Extended Communities | |
| [8092](https://www.rfc-editor.org/rfc/rfc8092) | BGP Large Communities Attribute | |

## VPN and MPLS

| RFC | Title | Limits |
|---|---|---|
| [4364](https://www.rfc-editor.org/rfc/rfc4364) | BGP/MPLS IP Virtual Private Networks (VPNs) | No internal peers in a [VRF](vrf.md#limits) |
| [4659](https://www.rfc-editor.org/rfc/rfc4659) | BGP-MPLS IP Virtual Private Network (VPN) Extension for IPv6 VPN | No internal peers in a VRF |
| [8277](https://www.rfc-editor.org/rfc/rfc8277) | Using BGP to Bind MPLS Labels to Address Prefixes | Only for L3VPN. One label for each route |
| [3032](https://www.rfc-editor.org/rfc/rfc3032) | MPLS Label Stack Encoding | Only Linux, for [VRFs](system-routes.md#vrfs) |
| [7432](https://www.rfc-editor.org/rfc/rfc7432) | BGP MPLS-Based Ethernet VPN | Route types 1 to 4. No MAC-VRFs |
| [9136](https://www.rfc-editor.org/rfc/rfc9136) | IP Prefix Advertisement in Ethernet VPN (EVPN) | Not in a VRF |
| [6514](https://www.rfc-editor.org/rfc/rfc6514) | BGP Encodings and Procedures for Multicast in MPLS/BGP IP VPNs | Only the PMSI Tunnel attribute |

## Flowspec, BGP-LS, and segment routing

| RFC | Title | Limits |
|---|---|---|
| [8955](https://www.rfc-editor.org/rfc/rfc8955) | Dissemination of Flow Specification Rules | The rules are not installed. No VPN rules |
| [8956](https://www.rfc-editor.org/rfc/rfc8956) | Dissemination of Flow Specification Rules for IPv6 | The rules are not installed. No VPN rules |
| [9117](https://www.rfc-editor.org/rfc/rfc9117) | Revised Validation Procedure for BGP Flow Specifications | |
| [9552](https://www.rfc-editor.org/rfc/rfc9552) | Distribution of Link-State and Traffic Engineering Information Using BGP | Only the exchange of routes |
| [8669](https://www.rfc-editor.org/rfc/rfc8669) | Segment Routing Prefix Segment Identifier Extensions for BGP | Only examined and sent again |
| [9252](https://www.rfc-editor.org/rfc/rfc9252) | BGP Overlay Services Based on Segment Routing over IPv6 (SRv6) | Only examined and sent again |

## Security

| RFC | Title | Limits |
|---|---|---|
| [2385](https://www.rfc-editor.org/rfc/rfc2385) | Protection of BGP Sessions via the TCP MD5 Signature Option | [Only Linux](tcp-md5.md) |
| [5082](https://www.rfc-editor.org/rfc/rfc5082) | The Generalized TTL Security Mechanism (GTSM) | [Only Linux](multihop-ttl.md) |
| [6811](https://www.rfc-editor.org/rfc/rfc6811) | BGP Prefix Origin Validation | Only IPv4 unicast and IPv6 unicast |
| [9324](https://www.rfc-editor.org/rfc/rfc9324) | Policy Based on the Resource Public Key Infrastructure (RPKI) without Route Refresh | [Keeps the received routes](rpki.md#changes-of-the-roas) |
| [6810](https://www.rfc-editor.org/rfc/rfc6810) | The Resource Public Key Infrastructure (RPKI) to Router Protocol | Only TCP without encryption |
| [8210](https://www.rfc-editor.org/rfc/rfc8210) | The Resource Public Key Infrastructure (RPKI) to Router Protocol, Version 1 | Only TCP without encryption |
| [6750](https://www.rfc-editor.org/rfc/rfc6750) | The OAuth 2.0 Authorization Framework: Bearer Token Usage | Only the token in the request header |

## Monitoring

| RFC | Title | Limits |
|---|---|---|
| [7854](https://www.rfc-editor.org/rfc/rfc7854) | BGP Monitoring Protocol (BMP) | No statistics messages |

> **Note:** RFC 5925 replaced RFC 2385. BloodyBGP does not support RFC 5925 (TCP-AO).

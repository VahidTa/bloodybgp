// Core set: codec, table and policy of GoBGP 3. Build it inside the GoBGP source tree (see bench/run.py).
package main

import (
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"net"
	"os"
	"sort"
	"strings"
	"time"

	"github.com/osrg/gobgp/v3/internal/pkg/config"
	"github.com/osrg/gobgp/v3/internal/pkg/table"
	"github.com/osrg/gobgp/v3/pkg/log"
	"github.com/osrg/gobgp/v3/pkg/packet/bgp"
)

var sink interface{}

func must(err error) {
	if err != nil {
		panic(err)
	}
}
func report(k string, ops int, v []int64) {
	sort.Slice(v, func(i, j int) bool { return v[i] < v[j] })
	fmt.Printf("%s|%.1f\n", k, float64(v[len(v)/2])/float64(ops))
}
func wire(name, file string) {
	b, err := os.ReadFile(file)
	must(err)
	f, err := hex.DecodeString(strings.TrimSpace(string(b)))
	must(err)
	m, err := bgp.ParseBGPMessage(f)
	must(err)
	o, err := m.Serialize()
	must(err)
	fmt.Fprintf(os.Stderr, "%s encoded %d bytes, identical=%v\n", name, len(o), string(o) == string(f))
	n := 500000
	var d, e []int64
	for k := 0; k < 4; k++ {
		t := time.Now()
		for i := 0; i < n; i++ {
			x, err := bgp.ParseBGPMessage(f)
			must(err)
			sink = x
		}
		a := time.Since(t).Nanoseconds()
		t = time.Now()
		for i := 0; i < n; i++ {
			x, err := m.Serialize()
			must(err)
			sink = x
		}
		c := time.Since(t).Nanoseconds()
		if k > 0 {
			d, e = append(d, a), append(e, c)
		}
	}
	report(name+" decode", n, d)
	report(name+" encode", n, e)
}
func attrs() []bgp.PathAttributeInterface {
	return []bgp.PathAttributeInterface{
		bgp.NewPathAttributeOrigin(0),
		bgp.NewPathAttributeAsPath([]bgp.AsPathParamInterface{bgp.NewAs4PathParam(2, []uint32{65002, 4200000099, 65100})}),
		bgp.NewPathAttributeMultiExitDisc(50),
		bgp.NewPathAttributeLocalPref(200),
		bgp.NewPathAttributeCommunities([]uint32{0xFDEA0064, 0xFDEA00C8}),
	}
}
func addr4(i int) string { b := make([]byte, 4); binary.BigEndian.PutUint32(b, 0x0A000000+uint32(i)<<8); return net.IP(b).String() }
func addr6(i int) string {
	b := make([]byte, 16)
	binary.BigEndian.PutUint64(b, 0x20010DB800000000+uint64(i)<<16)
	return net.IP(b).String()
}
func upd4(i int) *bgp.BGPMessage {
	return bgp.NewBGPUpdateMessage(nil, append(attrs(), bgp.NewPathAttributeNextHop("10.0.0.2")), []*bgp.IPAddrPrefix{bgp.NewIPAddrPrefix(24, addr4(i))})
}
func upd6(i int) *bgp.BGPMessage {
	return bgp.NewBGPUpdateMessage(nil, append(attrs(), bgp.NewPathAttributeMpReachNLRI("2001:db8::1", []bgp.AddrPrefixInterface{bgp.NewIPv6AddrPrefix(48, addr6(i))})), nil)
}

var peers = []*table.PeerInfo{
	{AS: 65002, LocalAS: 65001, ID: net.ParseIP("10.0.0.2"), Address: net.ParseIP("10.0.0.2"), LocalID: net.ParseIP("10.0.0.1")},
	{AS: 65002, LocalAS: 65001, ID: net.ParseIP("10.0.0.3"), Address: net.ParseIP("10.0.0.3"), LocalID: net.ParseIP("10.0.0.1")},
}

func count(tm *table.TableManager, f bgp.RouteFamily) (int, int) {
	return len(tm.Tables[f].GetDestinations()), len(tm.GetPathList(table.GLOBAL_RIB_NAME, 0, []bgp.RouteFamily{f}))
}
func rib(name string, f bgp.RouteFamily, mk func(int) *bgp.BGPMessage, pol *table.RoutingPolicy) {
	var ins, wd []int64
	var dn, pn int
	for k := 0; k < 16; k++ {
		now := time.Now()
		paths := [2][]*table.Path{}
		for p := range peers {
			for i := 0; i < 10000; i++ {
				paths[p] = append(paths[p], table.ProcessMessage(mk(i), peers[p], now)...)
			}
		}
		tm := table.NewTableManager(log.NewDefaultLogger(), []bgp.RouteFamily{f})
		t := time.Now()
		for p := range peers {
			for _, x := range paths[p] {
				if pol != nil {
					x = pol.ApplyPolicy(table.GLOBAL_RIB_NAME, table.POLICY_DIRECTION_IMPORT, x, &table.PolicyOptions{Info: peers[p]})
					if x == nil {
						continue
					}
				}
				sink = tm.Update(x)
			}
		}
		a := time.Since(t).Nanoseconds()
		dn, pn = count(tm, f)
		t = time.Now()
		for p := range peers {
			for _, x := range paths[p] {
				if pol != nil {
					continue
				}
				w := x.Clone(true)
				w.SetDropped(true)
				sink = tm.Update(w)
			}
		}
		b := time.Since(t).Nanoseconds()
		if d, _ := count(tm, f); d != 0 && pol == nil {
			panic("not empty")
		}
		if k > 0 {
			ins, wd = append(ins, a), append(wd, b)
		}
	}
	fmt.Fprintf(os.Stderr, "%s destinations=%d paths=%d\n", name, dn, pn)
	report(name+" insert", 20000, ins)
	if pol == nil {
		report(name+" withdraw", 20000, wd)
	}
}
func e2e() {
	var frames [][]byte
	for i := 0; i < 10000; i++ {
		b, err := upd4(i).Serialize()
		must(err)
		frames = append(frames, b)
	}
	fam := map[bgp.RouteFamily]bgp.BGPAddPathMode{bgp.RF_IPv4_UC: bgp.BGP_ADD_PATH_NONE}
	var v []int64
	var dn, pn int
	for k := 0; k < 16; k++ {
		tm := table.NewTableManager(log.NewDefaultLogger(), []bgp.RouteFamily{bgp.RF_IPv4_UC})
		t := time.Now()
		for _, p := range peers {
			for _, f := range frames {
				m, err := bgp.ParseBGPMessage(f)
				must(err)
				ok, err := bgp.ValidateUpdateMsg(m.Body.(*bgp.BGPUpdate), fam, true, false)
				if !ok {
					panic(err)
				}
				for _, x := range table.ProcessMessage(m, p, t) {
					sink = tm.Update(x)
				}
			}
		}
		if k > 0 {
			v = append(v, time.Since(t).Nanoseconds())
		}
		dn, pn = count(tm, bgp.RF_IPv4_UC)
	}
	fmt.Fprintf(os.Stderr, "wire destinations=%d paths=%d frame=%dB\n", dn, pn, len(frames[0]))
	report("ipv4 wire to table", 20000, v)
}
func main() {
	wire("ipv4", os.Args[1]+"/ipv4.hex")
	wire("ipv6", os.Args[1]+"/ipv6.hex")
	rib("ipv4 rib", bgp.RF_IPv4_UC, upd4, nil)
	rib("ipv6 rib", bgp.RF_IPv6_UC, upd6, nil)
	r := table.NewRoutingPolicy(log.NewDefaultLogger())
	pfx := func(n, p string) config.PrefixSet {
		return config.PrefixSet{PrefixSetName: n, PrefixList: []config.Prefix{{IpPrefix: p, MasklengthRange: "24..24"}}}
	}
	ds := config.DefinedSets{PrefixSets: []config.PrefixSet{pfx("deny", "10.0.0.0/12"), pfx("ok", "10.0.0.0/8")}}
	ds.BgpDefinedSets.CommunitySets = []config.CommunitySet{{CommunitySetName: "c", CommunityList: []string{"65002:100"}}}
	s1 := config.Statement{Name: "s1", Conditions: config.Conditions{MatchPrefixSet: config.MatchPrefixSet{PrefixSet: "deny"}}, Actions: config.Actions{RouteDisposition: config.ROUTE_DISPOSITION_REJECT_ROUTE}}
	s2 := config.Statement{Name: "s2", Conditions: config.Conditions{MatchPrefixSet: config.MatchPrefixSet{PrefixSet: "ok"}}, Actions: config.Actions{RouteDisposition: config.ROUTE_DISPOSITION_ACCEPT_ROUTE}}
	s2.Conditions.BgpConditions.MatchCommunitySet = config.MatchCommunitySet{CommunitySet: "c"}
	s2.Actions.BgpActions.SetLocalPref = 250
	s2.Actions.BgpActions.SetCommunity = config.SetCommunity{Options: "add", SetCommunityMethod: config.SetCommunityMethod{CommunitiesList: []string{"65001:999"}}}
	must(r.Reset(&config.RoutingPolicy{DefinedSets: ds, PolicyDefinitions: []config.PolicyDefinition{{Name: "p", Statements: []config.Statement{s1, s2}}}},
		map[string]config.ApplyPolicy{table.GLOBAL_RIB_NAME: {Config: config.ApplyPolicyConfig{ImportPolicyList: []string{"p"}, DefaultImportPolicy: config.DEFAULT_POLICY_TYPE_ACCEPT_ROUTE}}}))
	rib("ipv4 policy", bgp.RF_IPv4_UC, upd4, r)
	e2e()
}

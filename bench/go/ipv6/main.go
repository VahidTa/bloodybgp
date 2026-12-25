// IPv6 set for GoBGP 4. Build it inside the GoBGP source tree (see bench/run.py).
package main

import (
	"encoding/binary"
	"fmt"
	"io"
	"log/slog"
	"net/netip"
	"sort"
	"time"

	"github.com/osrg/gobgp/v4/internal/pkg/table"
	"github.com/osrg/gobgp/v4/pkg/config/oc"
	"github.com/osrg/gobgp/v4/pkg/packet/bgp"
)

var sink any
var logger = slog.New(slog.NewTextHandler(io.Discard, &slog.HandlerOptions{Level: slog.LevelError}))
var nh = netip.MustParseAddr("2001:db8::1")
var fam = bgp.RF_IPv6_UC

func must(err error) {
	if err != nil {
		panic(err)
	}
}
func report(k string, ops int, v []int64) {
	sort.Slice(v, func(i, j int) bool { return v[i] < v[j] })
	fmt.Printf("%s|%.1f|%.1f\n", k, float64(v[len(v)/2])/float64(ops), float64(v[0])/float64(ops))
}
func attrs(extra int, med uint32) []bgp.PathAttributeInterface {
	as := []uint32{65002, 4200000099, 65100}
	for i := 0; i < extra; i++ {
		as = append(as, 65100)
	}
	return []bgp.PathAttributeInterface{
		bgp.NewPathAttributeOrigin(0),
		bgp.NewPathAttributeAsPath([]bgp.AsPathParamInterface{bgp.NewAs4PathParam(2, as)}),
		bgp.NewPathAttributeMultiExitDisc(med),
		bgp.NewPathAttributeLocalPref(200),
		bgp.NewPathAttributeCommunities([]uint32{0xFDEA0064, 0xFDEA00C8}),
	}
}
func pfx(i int) bgp.NLRI {
	var b [16]byte
	binary.BigEndian.PutUint64(b[:], 0x2001000000000000|(uint64(i)*40503&0xffffff)<<16)
	n, err := bgp.NewIPAddrPrefix(netip.PrefixFrom(netip.AddrFrom16(b), 48))
	must(err)
	return n
}
func upd(first, count, extra int, med uint32) *bgp.BGPMessage {
	var l []bgp.PathNLRI
	for i := first; i < first+count; i++ {
		l = append(l, bgp.PathNLRI{NLRI: pfx(i)})
	}
	r, err := bgp.NewPathAttributeMpReachNLRI(fam, l, nh)
	must(err)
	return bgp.NewBGPUpdateMessage(nil, append(attrs(extra, med), r), nil)
}
func peer(n byte) *table.PeerInfo {
	g := &oc.Global{}
	p := &oc.Neighbor{}
	p.State.PeerType = oc.PEER_TYPE_EXTERNAL
	a := netip.AddrFrom4([4]byte{10, 0, 0, n})
	l := netip.AddrFrom4([4]byte{10, 0, 0, 1})
	as := uint32(65002)
	return table.NewPeerInfo(g, p, as, 65001, a, l, a, nh)
}
func codec(count int) {
	f, err := upd(0, count, 0, 50).Serialize()
	must(err)
	m, err := bgp.ParseBGPMessage(f)
	must(err)
	n := 200000 / count
	var d, e []int64
	for k := 0; k < 12; k++ {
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
		b := time.Since(t).Nanoseconds()
		if k > 0 {
			d, e = append(d, a), append(e, b)
		}
	}
	fmt.Printf("# frame of %d: %d bytes\n", count, len(f))
	report(fmt.Sprintf("decode, %d per message", count), n*count, d)
	report(fmt.Sprintf("encode, %d per message", count), n*count, e)
}
func newTable() *table.TableManager {
	return table.NewTableManager(logger, []bgp.Family{fam}, oc.RouteSelectionOptionsConfig{}, oc.UseMultiplePathsConfig{})
}
func check(tm *table.TableManager, d, p int) {
	x := len(tm.GetPathList(table.GLOBAL_RIB_NAME, 0, []bgp.Family{fam}))
	y := len(tm.GetBestPathList(table.GLOBAL_RIB_NAME, 0, []bgp.Family{fam}))
	if x != p || y != d {
		panic(fmt.Sprint("table ", y, x, " wanted ", d, p))
	}
}
func ins(tm *table.TableManager, w []*table.Path) {
	for _, p := range w {
		sink = tm.Update(p)
	}
}
func withdraw(tm *table.TableManager, w []*table.Path) int64 {
	t := time.Now()
	for _, p := range w {
		sink = tm.Update(p.Clone(true))
	}
	return time.Since(t).Nanoseconds()
}
func mk(peers []*table.PeerInfo, n int, med uint32, extra func(i, p int) int) []*table.Path {
	now := time.Now()
	var w []*table.Path
	for p, info := range peers {
		for i := 0; i < n; i++ {
			w = append(w, table.ProcessMessage(upd(i, 1, extra(i, p), med), info, now, false)...)
		}
	}
	return w
}
func zero(i, p int) int { return 0 }
func unique(tag string, n, reps int) {
	peers := []*table.PeerInfo{peer(2), peer(3)}
	to := peer(9)
	to.AS = 65009
	g := &oc.Global{}
	var a, b, c, d []int64
	for k := 0; k <= reps; k++ {
		w, u := mk(peers, n, 50, zero), mk(peers[:1], n, 60, zero)
		tm := newTable()
		t := time.Now()
		ins(tm, w)
		x := time.Since(t).Nanoseconds()
		check(tm, n, 2*n)
		best := tm.GetBestPathList(table.GLOBAL_RIB_NAME, 0, []bgp.Family{fam})
		sent := 0
		t = time.Now()
		for _, p := range best {
			o := table.UpdatePathAttrs(logger, g, to, p)
			for _, m := range table.CreateUpdateMsgFromPaths([]*table.Path{o}) {
				f, err := m.Serialize()
				must(err)
				sent += len(f)
			}
		}
		y := time.Since(t).Nanoseconds()
		if k == 0 {
			fmt.Printf("# export %d bytes\n", sent/n)
		}
		t = time.Now()
		ins(tm, u)
		z := time.Since(t).Nanoseconds()
		check(tm, n, 2*n)
		q := withdraw(tm, w)
		check(tm, 0, 0)
		if k > 0 {
			a, b, c, d = append(a, x), append(b, z), append(c, y), append(d, q)
		}
	}
	report(tag+" insert, own attributes", 2*n, a)
	report(tag+" replace the best path", n, b)
	report(tag+" export to an eBGP peer", n, c)
	// GoBGP withdraws the routes of a lost peer one at a time.
	report(tag+" remove a peer, own attributes", 2*n, append([]int64{}, d...))
	report(tag+" withdraw one by one, own attributes", 2*n, d)
}
func manyPeers(tag string, n, reps int) {
	var peers []*table.PeerInfo
	for p := byte(2); p < 10; p++ {
		peers = append(peers, peer(p))
	}
	var a, d []int64
	for k := 0; k <= reps; k++ {
		w := mk(peers, n, 50, func(i, p int) int { return (i + p + 2) % 4 })
		tm := newTable()
		t := time.Now()
		ins(tm, w)
		x := time.Since(t).Nanoseconds()
		check(tm, n, 8*n)
		y := withdraw(tm, w)
		check(tm, 0, 0)
		if k > 0 {
			a, d = append(a, x), append(d, y)
		}
	}
	report(tag+" insert, 8 peers", 8*n, a)
	report(tag+" remove 8 peers", 8*n, d)
}
func wire(tag string, n, per, reps int) {
	peers := []*table.PeerInfo{peer(2), peer(3)}
	var frames [][]byte
	for at := 0; at < n; at += per {
		f, err := upd(at, per, 0, 50).Serialize()
		must(err)
		frames = append(frames, f)
	}
	fams := map[bgp.Family]bgp.BGPAddPathMode{fam: bgp.BGP_ADD_PATH_NONE}
	var a, d []int64
	for k := 0; k <= reps; k++ {
		tm := newTable()
		w := make([]*table.Path, 0, 2*n)
		t := time.Now()
		for _, p := range peers {
			for _, f := range frames {
				m, err := bgp.ParseBGPMessage(f)
				must(err)
				ok, err := bgp.ValidateUpdateMsg(m.Body.(*bgp.BGPUpdate), fams, true, false, false)
				if !ok {
					panic(err)
				}
				l := table.ProcessMessage(m, p, t, false)
				ins(tm, l)
				w = append(w, l...)
			}
		}
		x := time.Since(t).Nanoseconds()
		check(tm, n, 2*n)
		y := withdraw(tm, w)
		check(tm, 0, 0)
		if k > 0 {
			a, d = append(a, x), append(d, y)
		}
	}
	report(fmt.Sprintf("%s message to table, %d per message", tag, per), 2*n, a)
	if per > 1 {
		report(tag+" remove a peer, shared attributes", 2*n, append([]int64{}, d...))
		report(tag+" withdraw one by one, shared attributes", 2*n, d)
	}
}
func main() {
	codec(4)
	codec(50)
	for _, c := range []struct {
		tag  string
		n, r int
	}{{"10k", 10000, 11}, {"100k", 100000, 5}} {
		unique(c.tag, c.n, c.r)
		wire(c.tag, c.n, 1, c.r)
		wire(c.tag, c.n, 50, c.r)
	}
	manyPeers("10k", 10000, 5)
}

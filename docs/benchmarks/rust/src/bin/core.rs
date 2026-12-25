//! Core set: codec, table and policy of RustyBGP.
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
use rustybgp_packet::bgp::*;
use rustybgp_table::policy::*;
use rustybgp_table::*;
use std::hint::black_box;
use std::net::*;
use std::sync::Arc;
use std::time::Instant;

fn hex(s: &str) -> Vec<u8> { (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect() }
fn report(k: &str, ops: u64, mut v: Vec<u128>) { v.sort(); println!("{k}|{:.1}", v[v.len() / 2] as f64 / ops as f64); }
fn codec() -> PeerCodec {
    let mut c = PeerCodec::new();
    c.set_family(Family::IPV4, FamilyState::default());
    c.set_family(Family::IPV6, FamilyState::default());
    c
}
fn attrs() -> PathAttributes {
    let mut p = vec![2u8, 3];
    for a in [65002u32, 4200000099, 65100] { p.extend(a.to_be_bytes()); }
    let mut c = vec![];
    for a in [0xFDEA0064u32, 0xFDEA00C8] { c.extend(a.to_be_bytes()); }
    PathAttributes::new(vec![
        Attribute::new_with_value(Attribute::ORIGIN, 0).unwrap(),
        Attribute::new_with_bin(Attribute::AS_PATH, p).unwrap(),
        Attribute::new_with_value(Attribute::MULTI_EXIT_DESC, 50).unwrap(),
        Attribute::new_with_value(Attribute::LOCAL_PREF, 200).unwrap(),
        Attribute::new_with_bin(Attribute::COMMUNITY, c).unwrap(),
    ])
}
fn n4(i: u32) -> Nlri { Nlri::V4(Ipv4Net { addr: Ipv4Addr::from(0x0A000000 + (i << 8)), mask: 24 }) }
fn n6(i: u32) -> Nlri { Nlri::V6(Ipv6Net { addr: Ipv6Addr::from(((0x20010DB800000000u64 + ((i as u64) << 16)) as u128) << 64), mask: 48 }) }
fn src(p: u8) -> Arc<Source> {
    Arc::new(Source::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, p)), IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 65002, 65001, Ipv4Addr::new(10, 0, 0, p), PeerRole::Ebgp))
}
fn wire(name: &str, frame: &[u8], family: Family, nh: Nexthop) {
    let mut c = codec();
    let ParsedMessage::Update(ParsedUpdate::Routes { reach, mp_reach, attrs, error_attrs, .. }) = c.parse_message(frame).unwrap() else { panic!() };
    assert!(error_attrs.is_empty());
    let r = reach.or(mp_reach).unwrap();
    assert_eq!(r.entries.len(), 4);
    let msg = Message::Update(Update::Reach { family, entries: r.entries, nexthop: Some(nh), attr: Arc::new(PathAttributes::new(attrs)) });
    let mut out: Vec<u8> = Vec::with_capacity(4096);
    c.encode_to(&msg, &mut out).unwrap();
    eprintln!("{name} encoded {} bytes, parse ok={}", out.len(), c.parse_message(&out).is_ok());
    let n = 500_000u64;
    let (mut d, mut e) = (vec![], vec![]);
    for k in 0..4 {
        let t = Instant::now();
        for _ in 0..n { black_box(c.parse_message(black_box(frame)).unwrap()); }
        let a = t.elapsed().as_nanos();
        let t = Instant::now();
        for _ in 0..n { out.clear(); black_box(c.encode_to(black_box(&msg), &mut out).unwrap()); }
        let b = t.elapsed().as_nanos();
        if k > 0 { d.push(a); e.push(b); }
    }
    report(&format!("{name} decode"), n, d);
    report(&format!("{name} encode"), n, e);
}
fn count(t: &Table, f: Family) -> (usize, usize) { let s = t.state(f); (s.num_destination as usize, s.num_path as usize) }
fn rib(name: &str, f: Family, mk: fn(u32) -> Nlri, nh: Nexthop, pol: Option<&PolicyAssignment>, reps: u32) {
    // With the argument `shared`, all routes of a peer point at one attribute set.
    let shared = std::env::args().any(|a| a == "shared");
    let s = [src(2), src(3)];
    let (mut ins, mut wd) = (vec![], vec![]);
    let mut c = (0, 0);
    for k in 0..reps + 1 {
        let mut work = vec![];
        for p in &s {
            let one = Arc::new(attrs());
            for i in 0..10_000 { work.push((p.clone(), mk(i), if shared { one.clone() } else { Arc::new(attrs()) })); }
        }
        let mut t = Table::new(0);
        let t0 = Instant::now();
        for (p, net, a) in work {
            let mut nh = Some(nh);
            let (filtered, post) = match pol { Some(pl) => apply_import(pl, None, &p, &net, &a, &mut nh), None => (false, a) };
            if filtered { continue; }
            black_box(t.insert(p, f, net, 0, nh, post, None, false, false, None, 0));
        }
        let x = t0.elapsed().as_nanos();
        c = count(&t, f);
        let t0 = Instant::now();
        for p in &s { black_box(t.drop(p.remote_addr, f)); }
        let y = t0.elapsed().as_nanos();
        assert_eq!(count(&t, f), (0, 0));
        if k > 0 { ins.push(x); wd.push(y); }
    }
    eprintln!("{name} destinations={} paths={}", c.0, c.1);
    report(&format!("{name} insert"), 20_000, ins);
    if pol.is_none() { report(&format!("{name} withdraw"), 20_000, wd); }
}
fn e2e(reps: u32) {
    let s = [src(2), src(3)];
    let mut c = codec();
    let frames: Vec<Vec<u8>> = (0..10_000).map(|i| {
        let m = Message::Update(Update::Reach { family: Family::IPV4, entries: vec![PathNlri::new(n4(i))], nexthop: Some(Nexthop::V4(Ipv4Addr::new(10, 0, 0, 2))), attr: Arc::new(attrs()) });
        let mut o = vec![]; c.encode_to(&m, &mut o).unwrap(); o
    }).collect();
    let mut v = vec![];
    let mut cn = (0, 0);
    for k in 0..reps + 1 {
        let mut t = Table::new(0);
        let t0 = Instant::now();
        for p in &s { for f in &frames {
            let m = c.parse_message(f).unwrap();
            for m in validate_message(m, true).unwrap() {
                if let Message::Update(Update::Reach { family, entries, nexthop, attr }) = m {
                    for e in entries { black_box(t.insert(p.clone(), family, e.nlri, e.path_id, nexthop, attr.clone(), None, false, false, None, 0)); }
                }
            }
        } }
        if k > 0 { v.push(t0.elapsed().as_nanos()); }
        cn = count(&t, Family::IPV4);
    }
    eprintln!("wire destinations={} paths={} frame={}B", cn.0, cn.1, frames[0].len());
    report("ipv4 wire to table", 20_000, v);
}
fn main() {
    let nh4 = Nexthop::V4(Ipv4Addr::new(10, 0, 0, 2));
    let nh6 = Nexthop::V6("2001:db8::1".parse().unwrap());
    wire("ipv4", &hex(include_str!("../../../ipv4.hex").trim()), Family::IPV4, nh4);
    wire("ipv6", &hex(include_str!("../../../ipv6.hex").trim()), Family::IPV6, nh6);
    rib("ipv4 rib", Family::IPV4, n4, nh4, None, 15);
    rib("ipv6 rib", Family::IPV6, n6, nh6, None, 15);
    let mut pt = PolicyTable::new();
    let ps = |n: &str, p: &str| DefinedSetConfig::Prefix { name: n.into(), prefixes: vec![PrefixConfig { ip_prefix: p.into(), mask_length_min: 24, mask_length_max: 24 }] };
    pt.add_defined_set(ps("deny", "10.0.0.0/12")).unwrap();
    pt.add_defined_set(ps("ok", "10.0.0.0/8")).unwrap();
    pt.add_defined_set(DefinedSetConfig::Community { name: "c".into(), patterns: vec!["65002:100".into()] }).unwrap();
    pt.add_statement("s1", vec![ConditionConfig::PrefixSet("deny".into(), MatchOption::Any)], Some(Disposition::Reject), Actions::default()).unwrap();
    pt.add_statement("s2", vec![ConditionConfig::PrefixSet("ok".into(), MatchOption::Any), ConditionConfig::CommunitySet("c".into(), MatchOption::Any)], Some(Disposition::Accept), Actions {
        community: Some(CommunityAction { action_type: CommunityActionType::Add, communities: vec![(65001 << 16) + 999] }),
        local_pref: Some(LocalPrefAction { value: 250 }), ..Default::default() }).unwrap();
    pt.add_policy("p", vec!["s1".into(), "s2".into()]).unwrap();
    let a = pt.build_assignment(None, "a", PolicyDirection::Import, Disposition::Accept, vec!["p".into()]).unwrap();
    rib("ipv4 policy", Family::IPV4, n4, nh4, Some(&a), 15);
    e2e(15);
}

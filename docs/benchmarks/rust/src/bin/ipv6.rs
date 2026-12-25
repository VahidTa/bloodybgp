//! IPv6 set for RustyBGP.
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
use rustybgp_packet::bgp::*;
use rustybgp_table::*;
use std::hint::black_box;
use std::net::*;
use std::sync::Arc;
use std::time::Instant;

fn report(k: &str, ops: u64, mut v: Vec<u128>) { v.sort(); println!("{k}|{:.1}|{:.1}", v[v.len() / 2] as f64 / ops as f64, v[0] as f64 / ops as f64); }
fn codec() -> PeerCodec { let mut c = PeerCodec::new(); c.set_family(Family::IPV6, FamilyState::default()); c }
fn attrs(extra: u64, med: u32) -> PathAttributes {
    let mut asns = vec![65002u32, 4200000099, 65100];
    for _ in 0..extra { asns.push(65100); }
    let mut p = vec![2u8, asns.len() as u8];
    for a in asns { p.extend(a.to_be_bytes()); }
    let mut c = vec![];
    for a in [0xFDEA0064u32, 0xFDEA00C8] { c.extend(a.to_be_bytes()); }
    PathAttributes::new(vec![
        Attribute::new_with_value(Attribute::ORIGIN, 0).unwrap(),
        Attribute::new_with_bin(Attribute::AS_PATH, p).unwrap(),
        Attribute::new_with_value(Attribute::MULTI_EXIT_DESC, med).unwrap(),
        Attribute::new_with_value(Attribute::LOCAL_PREF, 200).unwrap(),
        Attribute::new_with_bin(Attribute::COMMUNITY, c).unwrap(),
    ])
}
fn pfx(i: u64) -> Nlri { let h = (i * 40503) & 0xffffff; Nlri::V6(Ipv6Net { addr: Ipv6Addr::from(((0x2001000000000000u64 | (h << 16)) as u128) << 64), mask: 48 }) }
fn nh() -> Nexthop { Nexthop::V6("2001:db8::1".parse().unwrap()) }
fn src(p: u8) -> Arc<Source> {
    Arc::new(Source::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, p)), IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 65002, 65001, Ipv4Addr::new(10, 0, 0, p), PeerRole::Ebgp))
}
fn frame(first: u64, count: u64) -> Vec<u8> {
    let m = Message::Update(Update::Reach { family: Family::IPV6, entries: (first..first + count).map(|i| PathNlri::new(pfx(i))).collect(), nexthop: Some(nh()), attr: Arc::new(attrs(0, 50)) });
    let mut o = vec![]; codec().encode_to(&m, &mut o).unwrap(); o
}
fn run_codec(count: u64) {
    let f = frame(0, count);
    let mut c = codec();
    let ParsedMessage::Update(ParsedUpdate::Routes { reach, mp_reach, attrs, error_attrs, .. }) = c.parse_message(&f).unwrap() else { panic!() };
    assert!(error_attrs.is_empty());
    let r = reach.or(mp_reach).unwrap();
    assert_eq!(r.entries.len() as u64, count);
    let msg = Message::Update(Update::Reach { family: Family::IPV6, entries: r.entries, nexthop: Some(nh()), attr: Arc::new(PathAttributes::new(attrs)) });
    let mut out: Vec<u8> = Vec::with_capacity(4096);
    let n = 200_000 / count;
    let (mut d, mut e) = (vec![], vec![]);
    for k in 0..12 {
        let t = Instant::now();
        for _ in 0..n { black_box(c.parse_message(black_box(&f)).unwrap()); }
        let a = t.elapsed().as_nanos();
        let t = Instant::now();
        for _ in 0..n { out.clear(); black_box(c.encode_to(black_box(&msg), &mut out).unwrap()); }
        let b = t.elapsed().as_nanos();
        if k > 0 { d.push(a); e.push(b); }
    }
    println!("# frame of {count}: {} bytes", f.len());
    report(&format!("decode, {count} per message"), n * count, d);
    report(&format!("encode, {count} per message"), n * count, e);
}
fn check(t: &Table, d: u64, p: u64) { let s = t.state(Family::IPV6); assert_eq!((s.num_destination as u64, s.num_path as u64), (d, p)); }
type Work = Vec<(Arc<Source>, Nlri, Arc<PathAttributes>)>;
fn ins(t: &mut Table, w: Work) { for (p, net, a) in w { black_box(t.insert(p, Family::IPV6, net, 0, Some(nh()), a, None, false, false, None, 0)); } }
/// The eBGP branch of PeerExportContext::{pre_policy_defaults,export_attrs} (daemon/src/event/export.rs), which is private to the Linux-only daemon crate.
fn export_attrs(attrs: &Arc<PathAttributes>) -> Arc<PathAttributes> {
    let mut attr = attrs.clone();
    if attr.contains(Attribute::MULTI_EXIT_DESC) { Arc::make_mut(&mut attr).remove(Attribute::MULTI_EXIT_DESC); }
    let has = attr.contains(Attribute::AS_PATH);
    let mut n: PathAttributes = attr.iter()
        .filter(|a| !matches!(a.code(), Attribute::LOCAL_PREF | Attribute::ORIGINATOR_ID | Attribute::CLUSTER_LIST | Attribute::AIGP))
        .map(|a| if a.code() == Attribute::AS_PATH { a.as_path_strip_confed().as_path_prepend(65001) } else { a.clone() })
        .collect();
    if !has { n.insert(Attribute::empty_as_path().as_path_prepend(65001)); }
    let e = Arc::new(n);
    if !e.iter().any(|a| a.is_opaque()) { return e; }
    unreachable!()
}
fn withdraw_all(t: &mut Table, s: &[Arc<Source>], n: u64) { for p in s { for i in 0..n { black_box(t.remove(p.clone(), Family::IPV6, pfx(i), 0, None)); } } }
fn table_unique(tag: &str, n: u64, reps: u64) {
    let s = [src(2), src(3)];
    let mk = |s: &[Arc<Source>], med| -> Work { s.iter().flat_map(|p| (0..n).map(move |i| (p.clone(), pfx(i), Arc::new(attrs(0, med))))).collect() };
    let (mut a, mut b, mut c, mut d, mut e) = (vec![], vec![], vec![], vec![], vec![]);
    let mut out: Vec<u8> = Vec::with_capacity(4096);
    let mut cd = codec();
    for k in 0..=reps {
        let (w, w2, u) = (mk(&s, 50), mk(&s, 50), mk(&s[..1], 60));
        let mut t = Table::new(0);
        let t0 = Instant::now(); ins(&mut t, w); let x = t0.elapsed().as_nanos();
        check(&t, n, 2 * n);
        let best = t.collect_loc_rib_paths(&Family::IPV6);
        assert_eq!(best.len() as u64, n);
        let mut sent = 0;
        let t0 = Instant::now();
        for ch in &best {
            let p = ch.new_best().unwrap();
            let m = Message::Update(Update::Reach { family: Family::IPV6, entries: vec![PathNlri::new(ch.net.clone())], nexthop: Some(nh()), attr: export_attrs(&p.attr) });
            out.clear(); cd.encode_to(&m, &mut out).unwrap(); sent += out.len();
        }
        let y = t0.elapsed().as_nanos();
        if k == 0 { println!("# export {} bytes", sent as u64 / n); }
        drop(best);
        let t0 = Instant::now(); ins(&mut t, u); let z = t0.elapsed().as_nanos();
        check(&t, n, 2 * n);
        let t0 = Instant::now(); for p in &s { black_box(t.drop(p.remote_addr, Family::IPV6)); } let q = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        ins(&mut t, w2);
        let t0 = Instant::now(); withdraw_all(&mut t, &s, n); let r = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        if k > 0 { a.push(x); c.push(y); b.push(z); d.push(q); e.push(r); }
    }
    report(&format!("{tag} insert, own attributes"), 2 * n, a);
    report(&format!("{tag} replace the best path"), n, b);
    report(&format!("{tag} export to an eBGP peer"), n, c);
    report(&format!("{tag} remove a peer, own attributes"), 2 * n, d);
    report(&format!("{tag} withdraw one by one, own attributes"), 2 * n, e);
}
fn table_peers(tag: &str, n: u64, reps: u64) {
    let s: Vec<_> = (2..10).map(src).collect();
    let (mut a, mut d) = (vec![], vec![]);
    for k in 0..=reps {
        let w: Work = (0..8usize).flat_map(|p| { let s = &s; (0..n).map(move |i| (s[p].clone(), pfx(i), Arc::new(attrs((i + p as u64 + 2) % 4, 50)))) }).collect();
        let mut t = Table::new(0);
        let t0 = Instant::now(); ins(&mut t, w); let x = t0.elapsed().as_nanos();
        check(&t, n, 8 * n);
        let t0 = Instant::now(); for p in &s { black_box(t.drop(p.remote_addr, Family::IPV6)); } let y = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        if k > 0 { a.push(x); d.push(y); }
    }
    report(&format!("{tag} insert, 8 peers"), 8 * n, a);
    report(&format!("{tag} remove 8 peers"), 8 * n, d);
}
fn table_meds(tag: &str, n: u64, reps: u64) {
    let s: Vec<_> = (2..10).map(src).collect();
    let (mut a, mut d) = (vec![], vec![]);
    for k in 0..=reps {
        let w: Work = (0..8usize).flat_map(|p| { let s = &s; (0..n).map(move |i| (s[p].clone(), pfx(i), Arc::new(attrs(0, 50 + ((i + p as u64 + 2) % 5) as u32)))) }).collect();
        let mut t = Table::new(0);
        let t0 = Instant::now(); ins(&mut t, w); let x = t0.elapsed().as_nanos();
        check(&t, n, 8 * n);
        let t0 = Instant::now(); for p in &s { black_box(t.drop(p.remote_addr, Family::IPV6)); } let y = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        if k > 0 { a.push(x); d.push(y); }
    }
    report(&format!("{tag} insert, 8 peers, different MEDs"), 8 * n, a);
    report(&format!("{tag} remove 8 peers, different MEDs"), 8 * n, d);
}
fn load(t: &mut Table, s: &[Arc<Source>], frames: &[Vec<u8>], c: &mut PeerCodec) {
    for p in s { for f in frames {
        for m in validate_message(c.parse_message(f).unwrap(), true).unwrap() {
            if let Message::Update(Update::Reach { family, entries, nexthop, attr }) = m {
                for e in entries { black_box(t.insert(p.clone(), family, e.nlri, e.path_id, nexthop, attr.clone(), None, false, false, None, 0)); }
            }
        }
    } }
}
fn wire(tag: &str, n: u64, per: u64, reps: u64) {
    let s = [src(2), src(3)];
    let frames: Vec<_> = (0..n / per).map(|k| frame(k * per, per)).collect();
    let mut c = codec();
    let (mut a, mut d, mut e) = (vec![], vec![], vec![]);
    for k in 0..=reps {
        let mut t = Table::new(0);
        let t0 = Instant::now(); load(&mut t, &s, &frames, &mut c); let x = t0.elapsed().as_nanos();
        check(&t, n, 2 * n);
        let t0 = Instant::now(); for p in &s { black_box(t.drop(p.remote_addr, Family::IPV6)); } let y = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        load(&mut t, &s, &frames, &mut c);
        let t0 = Instant::now(); withdraw_all(&mut t, &s, n); let z = t0.elapsed().as_nanos();
        check(&t, 0, 0);
        if k > 0 { a.push(x); d.push(y); e.push(z); }
    }
    report(&format!("{tag} message to table, {per} per message"), 2 * n, a);
    if per > 1 {
        report(&format!("{tag} remove a peer, shared attributes"), 2 * n, d);
        report(&format!("{tag} withdraw one by one, shared attributes"), 2 * n, e);
    }
}
fn main() {
    run_codec(4); run_codec(50);
    for (tag, n, reps) in [("10k", 10_000u64, 11u64), ("100k", 100_000, 5)] {
        table_unique(tag, n, reps);
        wire(tag, n, 1, reps);
        wire(tag, n, 50, reps);
    }
    table_peers("10k", 10_000, 5);
    table_meds("10k", 10_000, 5);
}

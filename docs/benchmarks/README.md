# Benchmarks

These programs give the numbers in the [README](../../README.md#benchmarks). They time the BGP codec, the route tables and the policies of BloodyBGP, [RustyBGP](https://github.com/osrg/rustybgp) and [GoBGP](https://github.com/osrg/gobgp) with the same input and the same steps. No daemon and no network is involved.

## Run them

You need Python 3, Blood 0.0.22, Rust, Go, about 1.5 GB of disk space, and a computer that does nothing else.

```sh
python3 docs/benchmarks/run.py fetch      # RustyBGP and GoBGP, at the measured versions, into .blood/bench
python3 docs/benchmarks/run.py build
python3 docs/benchmarks/run.py run        # 9 rounds; `run 3` is faster and less exact
```

GoBGP 4.12 needs Go 1.25 or later. The published numbers for GoBGP 3.12 are from Go 1.18; to use two versions, give both:

```sh
python3 docs/benchmarks/run.py build --go /path/to/go1.18/bin/go --go4 /path/to/go1.25/bin/go
```

To compare two versions of BloodyBGP, run `build --only blood` in each.

## What is measured

| Set | BloodyBGP | RustyBGP | GoBGP |
|---|---|---|---|
| Core: codec, 20,000 routes, policy | [`core.blood`](../../src/bench/core.blood) | [`core.rs`](rust/src/bin/core.rs) | [`core/main.go`](go/core/main.go), 3.12.0 |
| IPv6 with larger tables | [`ipv6.blood`](../../src/bench/ipv6.blood) | [`ipv6.rs`](rust/src/bin/ipv6.rs) | [`ipv6/main.go`](go/ipv6/main.go), 4.12.0 |

- [`ipv4.hex`](ipv4.hex) and [`ipv6.hex`](ipv6.hex) are the two `UPDATE` messages of the codec tests.
- Each program does one pass that does not count, then prints its median pass.
- `run.py` starts the programs in turns, each round with a different one first, and prints the median of all rounds.
- The programs also check their results, such as the number of routes that a policy keeps. `run.py` stops if one of them reports an error.
- The tables of GoBGP are internal Go packages, so `build` copies the program into the source of GoBGP.
- RustyBGP's export rules are copied into its program, because its daemon does not build on macOS.

## Points to know

- A withdraw test removes all routes of two peers. BloodyBGP removes the routes of the last peer in one step. Thus, the value is not the time to withdraw one route.
- "Wire to table" includes the checks for a message from an external peer, in all three programs.
- The core set uses GoBGP 3.12.0. It is not the newest version. The IPv6 set uses GoBGP 4.12.0.

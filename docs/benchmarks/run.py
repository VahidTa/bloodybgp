#!/usr/bin/env python3
"""Build and run the benchmarks of the README: BloodyBGP, RustyBGP and GoBGP, in turns.

    docs/benchmarks/run.py fetch            get RustyBGP and GoBGP into .blood/bench
    docs/benchmarks/run.py build            build all programs (options: --go, --go4, --blood, --only blood)
    docs/benchmarks/run.py run [ROUNDS]     run them, 9 rounds if not given, and print the medians
"""
import argparse, os, re, shutil, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
WORK = os.path.join(ROOT, ".blood", "bench")
BIN = os.path.join(WORK, "bin")
RUSTYBGP = ("https://github.com/osrg/rustybgp", "34925722b46ebc0a052fde81a356849410cc7ed8")
GOBGP = "https://github.com/osrg/gobgp"
GO_VERSIONS = {"gobgp3": "v3.12.0", "gobgp4": "v4.12.0"}
# Name of the set: name of the column, command.
SETS = {
    "Core set": [
        ("BloodyBGP", ["blood_core"]),
        ("RustyBGP", ["rust_core"]),
        ("Rusty, shared", ["rust_core", "shared"]),
        ("GoBGP 3.12", ["go_core", HERE]),
    ],
    "IPv6 set": [
        ("BloodyBGP", ["blood_ipv6"]),
        ("RustyBGP", ["rust_ipv6"]),
        ("GoBGP 4.12", ["go_ipv6"]),
    ],
}


def sh(*cmd, cwd=ROOT, env=None):
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=cwd, env={**os.environ, **(env or {})}, check=True)


def fetch():
    os.makedirs(WORK, exist_ok=True)
    rusty = os.path.join(WORK, "rustybgp")
    if not os.path.isdir(rusty):
        sh("git", "clone", "--quiet", RUSTYBGP[0], rusty)
    sh("git", "-c", "advice.detachedHead=false", "checkout", "--quiet", RUSTYBGP[1], cwd=rusty)
    for name, tag in GO_VERSIONS.items():
        if not os.path.isdir(os.path.join(WORK, name)):
            sh("git", "-c", "advice.detachedHead=false", "clone", "--quiet", "--depth", "1", "--branch", tag, GOBGP, os.path.join(WORK, name))


def build(a):
    os.makedirs(BIN, exist_ok=True)
    for name in ("core", "ipv6"):
        sh(a.blood, "build", "--release", f"bench_{name}.main", "-o", os.path.join(BIN, "blood_" + name))
    if a.only == "blood":
        return
    rust = os.path.join(HERE, "rust")
    sh("cargo", "build", "--release", "--target-dir", os.path.join(WORK, "target"), cwd=rust)
    for name in ("core", "ipv6"):
        shutil.copy(os.path.join(WORK, "target", "release", name), os.path.join(BIN, "rust_" + name))
    # The tables of GoBGP are internal packages, so the program must be inside its source tree.
    for name, tree, go in (("core", "gobgp3", a.go), ("ipv6", "gobgp4", a.go4 or a.go)):
        at = os.path.join(WORK, tree, "cmd", "bench")
        os.makedirs(at, exist_ok=True)
        shutil.copy(os.path.join(HERE, "go", name, "main.go"), at)
        sh(go, "build", "-ldflags=-s -w", "-o", os.path.join(BIN, "go_" + name), "./cmd/bench", cwd=os.path.join(WORK, tree))


def measure(columns, rounds):
    """Medians by workload and column. Each round starts with another program."""
    times, order = {}, []
    for r in range(rounds):
        print(f"round {r + 1}, load {os.getloadavg()[0]:.1f}", file=sys.stderr, flush=True)
        k = r % len(columns)
        for col, cmd in columns[k:] + columns[:k]:
            p = subprocess.run([os.path.join(BIN, cmd[0])] + cmd[1:], capture_output=True, text=True)
            out = p.stdout + p.stderr
            if p.returncode != 0 or re.search("WRONG|FAILED|ERRORS|NOT EMPTY|GONE|CHANGES|EXPORT", out):
                sys.exit(f"{col} failed:\n{out[-2000:]}")
            for line in out.splitlines():
                f = line.split("|")
                if len(f) in (2, 3) and re.fullmatch(r"[0-9.]+", f[1]):
                    if f[0] not in order:
                        order.append(f[0])
                    times.setdefault((f[0], col), []).append(float(f[1]))
    return order, {k: statistics.median(v) for k, v in times.items()}


def run(rounds):
    for title, columns in SETS.items():
        columns = [c for c in columns if os.path.exists(os.path.join(BIN, c[1][0]))]
        if not columns:
            sys.exit("no programs: run `docs/benchmarks/run.py build` first")
        order, med = measure(columns, rounds)
        print(f"\n{title}, nanoseconds per operation, median of {rounds} runs\n")
        print("| Workload | " + " | ".join(c for c, _ in columns) + " |")
        print("|---|" + "---:|" * len(columns))
        for w in order:
            print(f"| {w} | " + " | ".join(f"{med[w, c]:.1f}" if (w, c) in med else "-" for c, _ in columns) + " |")


p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
p.add_argument("step", choices=["fetch", "build", "run"])
p.add_argument("rounds", nargs="?", type=int, default=9)
p.add_argument("--blood", default="blood")
p.add_argument("--go", default="go", help="Go for GoBGP 3.12")
p.add_argument("--go4", help="Go for GoBGP 4.12 (1.25 or later), if not the same")
p.add_argument("--only", choices=["blood"], help="build only the programs of BloodyBGP")
a = p.parse_args()
if a.step == "fetch":
    fetch()
elif a.step == "build":
    build(a)
else:
    run(a.rounds)

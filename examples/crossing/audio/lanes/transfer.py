"""Controlled handoff, Darwin arm64. See README.md."""
from compare import HERE, digest, run, m, linked, os, Path, random, sys, csv, json, median, r
import re
import subprocess

if sum(flag in sys.argv for flag in ("--eight", "--quad", "--audit")) > 1:
    raise SystemExit("choose one experiment")
# @ref LLP 0049.016.003#revision — substitute Eight for the Quad slot.
EIGHT = "--eight" in sys.argv
if EIGHT:
    sys.argv.remove("--eight")
AUDIT = EIGHT or "--audit" in sys.argv
if "--audit" in sys.argv:
    sys.argv.remove("--audit")
QUAD = "--quad" in sys.argv
if QUAD:
    sys.argv.remove("--quad")
QUAD = QUAD or AUDIT
K = ("base", "swap", "restore", "edit")
EXTRA = ("quad",) if QUAD else ()
NAMES = (*K, *EXTRA, "safe", "simd", "hand", "fused", "twice")
ARMS = (*NAMES, "repeat")
m.NAMES = ["_" + a + "_apply" for a in NAMES]
SIZES = (32, 34, 2048, 2050, 262144, 262146) if AUDIT else (32, 2048, 262144)
TRIALS = range(16)


def experiment():
    sources = ["ops.lsrk", "entry.lsrk", "second.in", "edit.in", "speed.c",
               "audit.rs" if AUDIT else "controls.rs", "hand.s", "cases.s"]
    if QUAD:
        sources.append("eight.in" if EIGHT else "quad.in")
    return {
        "mode": "eight" if EIGHT else "audit" if AUDIT else "quad" if QUAD else "handoff",
        "quad_providers": (["fold", "next_pair", "third", "fourth", "tail_pair"] if EIGHT
                           else ["fold", "next_pair"] if QUAD else []),
        "sources": {name: digest(HERE / name) for name in sources},
    }


def checked_manifest(w, legacy=False):
    ids = json.loads((w / "objects.json").read_text())
    if "experiment" in ids:
        assert ids["experiment"] == experiment(), "experiment or sources differ"
    else:
        # The four checked-in snapshots predate experiment descriptors.
        old = {"handoff": "handoff", "repeat": "handoff", "double": "quad", "audit": "audit"}
        assert legacy and w.parent == HERE and old.get(w.name) == experiment()["mode"], "unlabeled experiment"
    return ids


def kbuild(w, name, out, exe=None, bound=False, reject=False, provider="fold"):
    d = w / name
    flags = ["--require-loop-words", "entry.apply=ops.fold" + ("@7" if bound else "")]
    choice = "ops.fold"
    if name == "quad":
        choice += ",ops.next_pair"
        flags = ["--require-loop-words", "entry.apply=ops." + provider + "@14"]
        if EIGHT:
            choice += ",ops.third,ops.fourth,ops.tail_pair"
            flags = ["--require-loop-words", "entry.apply=ops.fold+ops.next_pair+ops.third+ops.fourth@28"]
    if exe:
        flags += ["--require-linked-entries", exe]
    cmd = [os.environ["LASER"], "build", "entry.lsrk", "--release", "--prove-asm",
           "--asm-only", choice, "--symbol-prefix", name + "_", "--codegen-group", "ops,entry",
           "--emit-abi", out, "--static-lib", out + "/lib.a", "--json", *flags]
    p = subprocess.run(cmd, cwd=d, text=True, capture_output=True)
    if reject:
        assert p.returncode and not (d / out).exists() and "cycle has 8 instructions, exceeds 7" in p.stderr + p.stdout
        return
    assert p.returncode == 0, (p.stdout, p.stderr)
    j = json.loads(p.stdout)
    if EIGHT and name == "quad":
        hits = j["native"]["loop_words"]["packets"]
        assert [h["provider"] for h in hits] == choice.split(",")[:-1]
    if exe:
        assert j["native"]["linked_entries"]["entries"][0]["function"] == "entry.apply"
        assert not j["caller_verified"]
    return j["native"]["loop_words"]["instructions"]


def build_k(w):
    w.mkdir()
    src = (HERE / "ops.lsrk").read_text()
    asm = next(s for s in src.splitlines() if "unsafe asm" in s)
    handoff = {"base": asm, "swap": asm.replace("v0.4s, v1.4s", "v1.4s, v0.4s"),
               "restore": (HERE / "second.in").read_text().rstrip(),
               "edit": (HERE / "edit.in").read_text().rstrip()}
    for name, line in handoff.items():
        d = w / name
        d.mkdir()
        (d / "ops.lsrk").write_text(src.replace(asm, line))
        (d / "entry.lsrk").write_bytes((HERE / "entry.lsrk").read_bytes())
        print(name, kbuild(w, name, "native"), flush=True)
    if QUAD:
        (w / "quad").mkdir()
        (w / "quad/entry.lsrk").write_bytes((HERE / "entry.lsrk").read_bytes())
        (w / "quad/ops.lsrk").write_bytes((HERE / ("eight.in" if EIGHT else "quad.in")).read_bytes())
        print("quad", kbuild(w, "quad", "native"), flush=True)


def link(w):
    run(w, "rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
        "-Ctarget-cpu=native", "-Cpanic=abort", HERE / ("audit.rs" if AUDIT else "controls.rs"), "-o", "rust.o")
    assert not run(w, "llvm-nm", "-u", "rust.o").strip()
    for obj in ("hand", "cases"):
        run(w, "clang", "-c", HERE / (obj + ".s"), "-o", obj + ".o")
    for name, flags in (("driver", []), ("redirect", ["-DREDIRECT"])):
        if AUDIT:
            flags.append("-DAUDIT")
        if QUAD:
            flags.append("-DADD_QUAD")
        run(w, "clang", "-O3", "-mcpu=native", "-std=c11", "-Wall", "-Wextra", "-Werror",
            *flags, "-Ibase/native", "-c", HERE / "speed.c", "-o", name + ".o")
    m.LIBS = [*(a + "/native/lib.a" for a in (*K, *EXTRA)), "rust.o", "hand.o", "cases.o"]
    # Keep the assembly control's 32-byte entry alignment intact.
    # Place it last so it doesn't quantize the other eight positions.
    hand = "_hand_apply"
    for o in r.ORDERS:
        order = [s for s in m.NAMES if s != hand]
        if o == "last":
            order.reverse()
            order[:2] = ["_fused_apply", "_twice_apply"]  # one assembly subsection
        (w / "order").write_text("_pad\n" + "\n".join([*order, hand]) + "\n")
        for i in r.LINKS:
            (w / "pad.s").write_text(f".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space {4+16*i}\n")
            run(w, "clang", "-Wl,-order_file,order", "-Wl,-dead_strip", "pad.s",
                "driver.o", *m.LIBS, "-o", o + str(i))

    run(w, "clang", "-Wl,-dead_strip", "redirect.o", *m.LIBS, "-o", "redirected")



def inspect(w, exe, out):
    symbols = {n: int(addr, 16) for addr, kind, n in
               (row.split() for row in run(w, "llvm-nm", "-gU", exe).splitlines())}
    pos = {"_" + a + "_apply": symbols["_" + a + "_apply"] for a in NAMES}
    linked.inspect(exe, pos.copy(), out=out)
    fixups = run(w, "xcrun", "dyld_info", "-fixups", exe)
    entries = {int(p, 16): int(v, 16) for p, v in re.findall(
        r"__DATA_CONST\s+__const\s+(0x\w+)\s+rebase\s+(0x\w+)", fixups)}
    routes = [entries[symbols["_routes"] + 8*i] for i in range(len(ARMS))]
    expected = [*pos.values(), pos["_base_apply"]]
    matches = routes == expected
    if exe.name == "redirected":
        assert not matches and routes[0] == pos["_restore_apply"] and routes[1:] == expected[1:]
    else:
        assert matches
    print(exe.name, "first route", hex(routes[0]), "base", hex(pos["_base_apply"]))
    listing = run(w, "llvm-objdump", "-d", exe)
    if EIGHT and exe.name != "redirected":
        for symbol in ("_quad_apply", "_simd_apply", "_hand_apply"):
            body = listing.split("<" + symbol + ">:\n")[1].split("\n\n")[0]
            branches = re.findall(r"(?m)^([0-9a-f]+): \w+\s+b\.\w+\s+0x(\w+)", body)
            heads = [int(j, 16) for i, j in branches if int(j, 16) < int(i, 16)]
            assert len(heads) == (2 if symbol == "_quad_apply" else 1)
            print(exe.name, symbol, "loop heads mod 64", [h % 64 for h in heads])
    # External control restricted to these reviewable linear loops.
    # Pair counts come from manual inspection of pointer advances.
    wide = [("quad", 4 if EIGHT else 2)] if QUAD else []
    for name, pairs in [*wide, ("base", 1), ("swap", 1), ("restore", 1), ("edit", 1),
                        ("fused", 1), ("twice", 2), ("hand", 8)]:
        body = listing.split("<_" + name + "_apply>:\n")[1].split("\n\n")[0]
        assert not re.search(r"\b(bl|blr|br)\s", body)
        branches = re.findall(r"(?m)^([0-9a-f]+): \w+\s+b\.\w+\s+0x(\w+)", body)
        loops = [(int(i, 16), int(j, 16)) for i, j in branches if int(j, 16) < int(i, 16)]
        if EIGHT and name == "quad":
            main, tail = loops
            assert main[0] < tail[1]
            loops = [main]
        [(end, start)] = loops
        loop = [line for line in body.splitlines() if ":" in line and
                start <= int(line.split(":")[0], 16) <= end]
        assert len(loop) * 4 == end - start + 4
        restore = any("mov.16b" in line for line in loop)
        policy = not restore and len(loop) <= 7 * pairs
        assert policy == (name in ("base", "swap", "twice", "hand", "quad")), (name, loop)
        if exe.name == "first0":
            print(name, "cycle", len(loop), "pairs", pairs, "restore", restore)
    return pos


def examine(w):
    ids = {"experiment": experiment()}
    if QUAD:
        selected = json.loads((w / "quad/native/ops.selection.json").read_text())["assembly"]["selections"]
        assert sorted(v["function"] for v in selected) == sorted(ids["experiment"]["quad_providers"])
    with (w / "linked.csv").open("w") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for o in r.ORDERS:
            variants = {n: set() for n in NAMES}
            for i in r.LINKS:
                exe = w / (o + str(i))
                pos = inspect(w, exe, out)
                order = [a for a in NAMES if a != "hand"]
                if o == "last":
                    order.reverse()
                    order[:2] = ["fused", "twice"]
                assert sorted(order, key=lambda a: pos["_" + a + "_apply"]) == order
                for name in NAMES:
                    variants[name].add(pos["_" + name + "_apply"] % 64)
                run(w, exe)
                ids[exe.name] = digest(exe)
            print(o, "positions", {n: len(s) for n, s in variants.items()})
            assert all(len(variants[n]) == 4 for n in (*K, *EXTRA))
        inspect(w, w / "redirected", out)
    ids["linked.csv"] = digest(w / "linked.csv")
    (w / "objects.json").write_text(json.dumps(ids, indent=2) + "\n")


def check_quad(w):
    for provider in (("fold",) if EIGHT else ("fold", "next_pair")):
        checked = "checked-" + provider
        size = kbuild(w, "quad", checked, w / "first0", provider=provider)
        assert digest(w / "quad" / checked / "lib.a") == digest(w / "quad/native/lib.a")
        print("quad", provider, "cycle", size)


def check(w):
    if QUAD:
        check_quad(w)
    for name in K:
        n = kbuild(w, name, "seen", w / "first0")
        kbuild(w, name, "demand", w / "first0", True, n > 7)
        print(name, "structural budget", n <= 7, flush=True)
    kbuild(w, "base", "moved", w / "last3", True)
    kbuild(w, "base", "redirect", w / "redirected", True)
    d = w / "base"
    (d / "ops.lsrk").write_text((HERE / "ops.lsrk").read_text() +
        "\npub fn spare(x:u32)->u32:\n  facets no_gc, fuel\n  certify no_alloc\n  return x^1\n")
    kbuild(w, "base", "sibling", bound=True)
    libs = [a + "/native/lib.a" for a in (*K, *EXTRA) if a != "base"]
    run(w, "clang", "-Wl,-dead_strip", "driver.o", "base/sibling/lib.a", *libs, "rust.o",
        "hand.o", "cases.o", "-o", "sibling")
    kbuild(w, "base", "sibling-link", w / "sibling", True)
    with (w / "sibling.csv").open("w") as out:
        inspect(w, w / "sibling", out)
    run(w, w / "sibling")
    (d / "ops.lsrk").write_bytes((HERE / "ops.lsrk").read_bytes())
    print("move and sibling accepted, redirected table accepted by entry check alone")



def measure(w):
    rng = random.Random(142)
    ids = checked_manifest(w)
    jobs = [(o, i) for o in r.ORDERS for i in r.LINKS]
    for name, expected in ids.items():
        if name != "experiment":
            assert digest(w / name) == expected
    with (w / "samples.csv").open("x") as out:
        print("order,link,trial,n,pass,arm,reps,elapsed", file=out)
        for t in rng.sample(list(TRIALS), len(TRIALS)):
            for o, i in rng.sample(jobs, len(jobs)):
                rows = run(w, w / (o + str(i)), str(t)).splitlines()
                assert len(rows) == len(SIZES) * 2 * len(ARMS)
                for line in rows:
                    print(o, i, t, line, sep=",", file=out)
    ids["samples.csv"] = digest(w / "samples.csv")
    (w / "objects.json").write_text(json.dumps(ids, indent=2) + "\n")


def report(w):
    ids = checked_manifest(w, legacy=True)
    if EIGHT:
        print("Eight in quad slot, four pairs plus tail_pair cleanup")
    for name in ("samples.csv", "linked.csv"):
        assert digest(w / name) == ids[name]
    data = {}
    elapsed = []
    with (w / "samples.csv").open() as f:
        for row in csv.DictReader(f):
            n = int(row["n"])
            key = (n, row["order"], int(row["link"]), int(row["trial"]),
                   ARMS[int(row["arm"])], int(row["pass"]))
            assert key not in data and int(row["reps"]) == (4194304 if n >= 262144 else 16777216) // n
            elapsed.append(int(row["elapsed"]))
            data[key] = elapsed[-1] / int(row["reps"])
    print(len(data), "batches, ns min and median", min(elapsed), median(elapsed))
    r.TRIALS = TRIALS
    for n in SIZES:
        for o in r.ORDERS:
            rows = [[{a: (data[n, o, i, t, a, 0] + data[n, o, i, t, a, 1])/2 for a in ARMS}
                     for t in TRIALS] for i in r.LINKS]
            print(n, o, "ns", *(a + "=%.3f" % median(x[a] for p in rows for x in p) for a in ARMS))
            pairs = [(a, "base") for a in ARMS[1:]]
            if QUAD:
                pairs.extend(("quad", b) for b in ("safe", "simd", "hand", "twice"))
            for a, b in pairs:
                ratios = [[x[a] / x[b] for x in p] for p in rows]
                mid, lo, hi = m.interval(ratios)
                low, high = r.joint(ratios)
                print(n, o, a + "/" + b, f"{mid:.4f} [{lo:.4f},{hi:.4f}] joint [{low:.4f},{high:.4f}]")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("python3 transfer.py [--quad|--audit|--eight] prepare|measure|report DIRECTORY (assertions required)")
    root = Path(sys.argv[2]).resolve()
    if sys.argv[1] == "prepare":
        build_k(root)
        link(root)
        examine(root)
        check(root)
    else:
        {"measure": measure, "report": report}[sys.argv[1]](root)

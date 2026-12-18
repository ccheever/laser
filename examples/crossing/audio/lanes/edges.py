"""Darwin Arm64 caller control. See LLP 0049.016.005 and README."""
from compare import HERE, digest, run, m, linked, os, Path, random, sys, csv, json, median, r
import re
import subprocess

STAGED = "--staged" in sys.argv
if STAGED:
    sys.argv.remove("--staged")

ARMS = ("eight_apply", "group_apply", "edge_apply", "group_run", "safe_apply",
        "simd_apply", "vector_apply", "split_apply", "hand_apply", "edge_apply")
EXTRA = ("separate_run",)
SIZES = (*range(32, 48, 2), 2048, 2062, 262144, 262158)
TRIALS = range(16)
CHOICE = "ops.fold,ops.next_pair,ops.third,ops.fourth,ops.tail_pair"
K = ("eight", "group", "edge")
if STAGED:
    ARMS = ARMS[:4] + ("tail_apply",) + ARMS[4:]
    K += ("tail",)


def sources():
    return {f: digest(HERE / f) for f in ("entry.lsrk", "eight.in", "sixteen.in",
                                          "speed.c", "audit.rs", "edges.rs", "hand.s") +
            (("staged.in",) if STAGED else ())}


def build(w, name, image=None, refuse=False):
    d = w / name
    caller = "entry.unpack" if name == "frame" else "entry.apply"
    directed = name in ("edge", "tail", "frame") and not refuse
    if not image and not refuse:
        d.mkdir()
        entry = "frame.in" if name == "frame" else "entry.lsrk"
        (d / "entry.lsrk").write_bytes((HERE / entry).read_bytes())
        src = {"eight":"eight.in", "tail":"staged.in"}.get(name, "sixteen.in")
        (d / "ops.lsrk").write_bytes((HERE / src).read_bytes())
    choice = CHOICE + (",ops.next_tail" if name == "tail" else "")
    out = "fail" if refuse else "checked" if image else "native"
    root = "ops.run" if name == "group" and not refuse else caller
    patterns = CHOICE.split(",")[:-1] * (1 if name == "eight" else 2)
    flags = ["--require-loop-words", root+"="+"+".join(patterns)+"@"+str(len(patterns)*7)]
    if directed:
        flags.extend(["--inline-edge", caller+"=ops.run"])
    if image:
        flags.extend(["--require-linked-entries", image])
    cmd = [os.environ["LASER"], "build", "entry.lsrk", "--release", "--prove-asm",
           "--asm-only", choice, "--symbol-prefix", name+"_", "--codegen-group", "ops,entry",
           "--emit-abi", out, "--static-lib", out+"/lib.a", "--json", *flags]
    p = subprocess.run(cmd, cwd=d, text=True, capture_output=True)
    if refuse:
        assert p.returncode and "relocation" in p.stderr and not (d / out).exists(), p.stderr
        print(name, "entry refused", p.stderr.strip())
        return
    assert p.returncode == 0, p.stderr
    j = json.loads(p.stdout)
    native = j["native"]
    assert [x["provider"] for x in native["loop_words"]["packets"]] == patterns
    assert not j["caller_verified"] and not j["linked_verified"]
    if directed:
        assert native["inline_edges"] == [dict(caller=caller, callee="ops.run", status_assignments=1)]
    if image:
        assert native["linked_entries"]["entries"][0]["function"] == root
        assert digest(d / out / "lib.a") == digest(d / "native/lib.a")
    print(name, out, root, native["loop_words"]["instructions"], digest(d / out / "lib.a"), flush=True)


def driver(arms=ARMS, lengths=SIZES):
    # Retain the exact checked sample and scheduling loops. Specialize the
    # table and size list here so earlier hashed input files stay immutable.
    template = (HERE / "speed.c").read_text()
    start = template.index("extern Fn")
    end = template.index("enum { COUNT")
    declarations = "extern Fn "+", ".join(arms[:-1])+";\n"
    table = "Fn *const routes[] = {"+", ".join(arms)+"};\n"
    sizes = "32,34,2048,2050,FULL,FULL+2"
    assert template.count(sizes) == 1
    code = (template[:start]+declarations+table+template[end:]).replace(sizes, ",".join(map(str, lengths)))
    # Largest residue plus seven words of offset and one checked sentinel.
    assert code.count("FULL+16") == 3
    return code.replace("FULL+16", "FULL+32")


def inspect(w, exe, out, arms=ARMS, extra=EXTRA):
    sym = {n:int(addr,16) for addr, kind, n in
           (row.split() for row in run(w, "llvm-nm", "-gU", exe).splitlines())}
    names = ["_"+a for a in (*arms[:-1], *extra)]
    pos = {n:sym[n] for n in names}
    linked.inspect(exe, pos.copy(), out=out)
    table = run(w, "xcrun", "dyld_info", "-fixups", exe)
    entries = {int(p,16):int(v,16) for p,v in re.findall(
        r"__DATA_CONST\s+__const\s+(0x\w+)\s+rebase\s+(0x\w+)", table)}
    assert [entries[sym["_routes"] + 8*i] for i in range(len(arms))] == [pos["_"+a] for a in arms]
    listing = run(w, "llvm-objdump", "-d", exe)
    for name in names:
        body = listing.split("<"+name+">:\n")[1].split("\n\n")[0]
        calls = re.findall(r"\bbl\s+0x\w+ <([^>]+)>", body)
        assert len(calls) == len(re.findall(r"\bbl\s", body))
        expected = {"_group_apply":["_group_run"], "_split_apply":["_separate_run"]}.get(name, [])
        assert calls == expected and not re.search(r"\b(blr|br)\s", body), (name, calls)
        if name in ("_edge_apply", "_tail_apply", "_group_run", "_eight_apply", "_vector_apply", "_hand_apply"):
            jumps = re.findall(r"(?m)^([0-9a-f]+): \w+\s+b\.\w+\s+0x(\w+)", body)
            heads = [int(j,16)%64 for i,j in jumps if int(j,16)<int(i,16)]
            print(exe.name, name, "back targets mod 64", heads)
    return pos


def frame(w):
    # Isolate a non-forwarding client, outside both timing tables.
    w.mkdir()
    build(w, "frame")
    build(w, "frame", refuse=True)
    run(w, "clang", "-O2", "-std=c11", "-Wall", "-Wextra", "-Werror", "-Iframe/native",
        HERE/"frame.c", "frame/native/lib.a", "-o", "unpack")
    build(w, "frame", w/"unpack")
    run(w, w/"unpack")
    print("frame", 259*258, "length combinations checked", digest(w/"unpack"))


def prepare(w):
    w.mkdir()
    for name in K:
        build(w, name)
    build(w, "group", refuse=True)
    assemble(w)


def assemble(w):
    for stem in ("ops", "entry"):
        for ext in ("portable.lsrw", "portable.json"):
            f = stem+"."+ext
            assert digest(w/"group/native"/f) == digest(w/"edge/native"/f)
    assert digest(w/"group/native/ops.selection.lean") == digest(w/"edge/native/ops.selection.lean")
    for name in ("audit", "edges"):
        run(w, "rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
            "-Ctarget-cpu=native", "-Cpanic=abort", HERE / (name+".rs"), "-o", name+".o")
        assert not run(w, "llvm-nm", "-u", name+".o").strip()
    run(w, "clang", "-c", HERE / "hand.s", "-o", "hand.o")
    (w/"driver.c").write_text(driver())
    run(w, "clang", "-O3", "-mcpu=native", "-std=c11", "-Wall", "-Wextra", "-Werror",
        "-DAUDIT", "-Ieight/native", "-c", "driver.c", "-o", "driver.o")
    libs = [*(a+"/native/lib.a" for a in K), "audit.o", "edges.o", "hand.o"]
    ids = {}
    with (w/"linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for o in r.ORDERS:
            order = ["_"+a for a in (*ARMS[:-2], *EXTRA)]
            if o == "last":
                order.reverse()
            order.append("_hand_apply")
            (w/"order").write_text("_pad\n"+"\n".join(order)+"\n")
            positions = {n:set() for n in order}
            for i in r.LINKS:
                exe = w / (o+str(i))
                (w/"pad.s").write_text(f".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space {4+16*i}\n")
                run(w, "clang", "-Wl,-order_file,order", "-Wl,-dead_strip", "pad.s",
                    "driver.o", *libs, "-o", exe)
                pos = inspect(w, exe, out)
                assert sorted(pos, key=pos.get) == order
                for n,v in pos.items():
                    positions[n].add(v%64)
                run(w, exe)
                ids[exe.name] = digest(exe)
            assert all(len(v)==4 for n,v in positions.items() if n!="_hand_apply")
    for name in K:
        build(w, name, w/"first0")
    verify(w)
    ids["linked.csv"] = digest(w/"linked.csv")
    (w/"objects.json").write_text(json.dumps(dict(sources=sources(), arms=ARMS,
        driver=digest(w/"driver.c"), files=ids), indent=2)+"\n")


def verify(w):
    # The root has no relocations. Bind every layout's linked bytes to the
    # exact extent compared with the object by Laser in first0.
    with (w/"linked.csv").open() as f:
        rows = list(csv.DictReader(f))
    layouts = {o+str(i) for o in r.ORDERS for i in r.LINKS}
    from hashlib import sha256
    sections = {}
    for exe in sorted(layouts):
        base, size, off = linked.text_section(w/exe)
        sections[exe] = base, (w/exe).read_bytes()[off:off+size]
    totals, bodies = {}, {}
    for name in K:
        lib = w/name/"native/lib.a"
        sizes = re.findall(r"Section \(__TEXT, __text\): (\d+)", run(w, "llvm-size", "-m", lib))
        assert len(sizes) == 1
        totals[name] = int(sizes[0])
        symbols = re.findall(r" T (\S+)", run(w, "llvm-nm", "-gU", lib))
        assert sorted(symbols) == ["_"+name+"_apply", "_"+name+"_run"]
        d = w/name/"checked"
        assert digest(lib) == digest(d/"lib.a")
        native = json.loads((d/"selection.json").read_text())["native"]
        entry, = native["linked_entries"]["entries"]
        leaf, = native["object_leaves"]
        symbol = "_group_run" if name == "group" else "_"+name+"_apply"
        assert entry["symbol"] == leaf["symbol"] == symbol and entry["policy"] == "call_free"
        matches = [x for x in rows if x["symbol"] == symbol]
        assert len(matches) == len(layouts) and {x["exe"] for x in matches} == layouts
        ref, = (x for x in matches if x["exe"] == "first0")
        assert int(ref["address"], 16) == entry["address"]
        assert int(ref["bytes"]) == entry["bytes"] == 4*leaf["instructions"]
        bodies[name] = ref["sha256"]
        for x in matches:
            base, text = sections[x["exe"]]
            start = int(x["address"], 16) - base
            extent = int(x["bytes"])
            assert 0 <= start <= len(text)-extent and extent >= entry["bytes"]
            data = text[start:start+extent]
            assert sha256(data).hexdigest() == x["sha256"]
            assert sha256(data[:entry["bytes"]]).hexdigest() == bodies[name]
            # The final symbol before the aligned hand routine may have
            # a 4-byte zero pad after the complete object extent.
            if extent != entry["bytes"]:
                assert data[entry["bytes"]:] == bytes(4)
                print(x["exe"], symbol, "4 padding bytes after object")
        print(name, digest(lib), "object text", totals[name], symbol, ref["bytes"], bodies[name],
              "layouts", len(matches))
    assert bodies["edge"] == bodies["group"]
    assert totals["edge"] <= 2*totals["group"]


def manifest(w):
    import hashlib
    info = json.loads((w/"objects.json").read_text())
    assert info["sources"] == sources() and info["arms"] == list(ARMS)
    assert info["driver"] == hashlib.sha256(driver().encode()).hexdigest()
    return info


def measure(w):
    info = manifest(w)
    ids = info["files"]
    jobs = [(o, i) for o in r.ORDERS for i in r.LINKS]
    for name, expected in ids.items():
        assert digest(w/name) == expected
    rng = random.Random(144)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,n,pass,arm,reps,elapsed", file=out)
        for t in rng.sample(list(TRIALS), len(TRIALS)):
            for o,i in rng.sample(jobs, len(jobs)):
                rows = run(w, w/(o+str(i)), str(t)).splitlines()
                assert len(rows) == len(SIZES)*2*len(ARMS)
                for line in rows:
                    print(o, i, t, line, sep=",", file=out)
    ids["samples.csv"] = digest(w/"samples.csv")
    (w/"objects.json").write_text(json.dumps(info, indent=2)+"\n")


def report(w):
    info = manifest(w)
    for name in ("samples.csv","linked.csv"):
        assert digest(w/name) == info["files"][name]
    data = {}
    with (w/"samples.csv").open() as f:
        for x in csv.DictReader(f):
            n = int(x["n"])
            key = n, x["order"], int(x["link"]), int(x["trial"]), int(x["arm"]), int(x["pass"])
            reps = int(x["reps"])
            assert key not in data and reps == (4194304 if n>=262144 else 16777216)//n
            data[key] = int(x["elapsed"])/reps
    assert len(data) == len(SIZES)*len(r.ORDERS)*len(r.LINKS)*len(TRIALS)*len(ARMS)*2
    target = "tail" if STAGED else "edge"
    print(f"words,order,arm,median_ns,{target}_over_arm,lower,upper,joint_lower,joint_upper")
    r.TRIALS = TRIALS
    for n in SIZES:
        for o in r.ORDERS:
            def means(a):
                return [[(data[n,o,i,t,a,0]+data[n,o,i,t,a,1])/2 for t in TRIALS] for i in r.LINKS]
            subject = means(ARMS.index(target+"_apply"))
            for a, label in enumerate(ARMS):
                other = means(a)
                if a == len(ARMS)-1:
                    label = "repeat"
                ratios = [[x/y for x,y in zip(xs,ys)] for xs,ys in zip(subject,other)]
                mid,lo,hi = m.interval(ratios)
                low,high = r.joint(ratios)
                ns = median(x for row in other for x in row)
                print(n,o,label,f"{ns:.4f}",*(f"{v:.5f}" for v in (mid,lo,hi,low,high)),sep=",")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("python3 edges.py [--staged] prepare|verify|measure|report|frame DIRECTORY (assertions required)")
    {"frame":frame, "prepare":prepare, "verify":verify, "measure":measure, "report":report}[sys.argv[1]](Path(sys.argv[2]).resolve())

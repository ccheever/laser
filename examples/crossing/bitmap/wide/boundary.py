"""Value-call and inner-loop experiments for LLP 0049.016.007 and 008."""
import csv
import json
import os
from pathlib import Path
import random
import re
from statistics import median
import sys

from aligned import LINKS, ORDERS, loop
from comparison import driver
from front import digest, linked
from paired_bitmap import ratio
from trial import HERE, base, change, run


def controls(w, yuv):
    # Same Rust text with distinct exported names. Use the same grouping
    # pipeline as K for the joint build. Leave the ordinary objects separate.
    source = yuv/"source/compare_neon64.cc"
    assert digest(source)==base.LIBYUV
    run(w,"clang++","-mcpu=native","-O3","-I",yuv/"include","-c",source,"-o","yuv.o")
    worker = (HERE.parent/"rust.rs").read_text()+"\n"+(HERE/"chains.rs.in").read_text()
    client = (HERE/"client.rs.in").read_text()
    # Build a split client with the always-inline implementation in
    # the same crate as well as the two exported Rust clients.
    merged = client[client.index("fn normalize"):client.index("/// # Safety")]
    merged += client[client.rindex("/// # Safety"):].replace("fn split(","fn merged(").replace(
        "dual_rs(", "scan_chains::<false>(")
    if SHARED:
        # Match both K changes separately from the original Rust split.
        bounded = change(merged[merged.index("/// # Safety"):], "fn merged(", "fn bounded(")
        bounded = change(bounded, "if a.len == 0 {", "if a.len < 4 {")
        merged += "\n"+change(bounded, "    let start =", "    let b = Slice { len: a.len, ..b };\n    let start =")
    rust = ["rustc","--edition=2024","-Copt-level=3","-Ctarget-cpu=native",
            "-Cpanic=abort","--crate-type=lib"]
    for kind in ("plain","joint"):
        for stem,src in [("worker",worker),("entry",client)]:
            if kind=="joint":
                for name in ("natural","tuned","dual_rs","four_rs","client","split"):
                    src = re.sub(r"\b"+name+r"\b","joint_"+name,src)
            if kind=="plain" and stem=="worker":
                src += "\n"+merged
            name = kind+"_"+stem
            (w/(name+".rs")).write_text(src)
            run(w,*rust,"--emit="+("llvm-bc" if kind=="joint" else "obj"), name+".rs")
    run(w,"llvm-link","joint_worker.bc","joint_entry.bc","-o","joint.bc")
    run(w,"clang","-x","ir","-O3","-fno-strict-aliasing","-ffp-contract=off",
        "-fno-fast-math","-c","joint.bc","-o","joint.o")

SIZES = (*range(32,513,32), 4096,32768, *range(130912,131073,32),262144)
ROUTES = {
    "inline":"fast_value_different", "wrapper":"base_value_different",
    "direct":"base_value_scan", "matched":"dual_rs", "client":"client",
    "joint":"joint_client", "tuned":"tuned", "assembly":"guarded_dot",
    "split_inline":"fast_value_split", "split":"base_value_split",
    "split_rs":"split", "split_joint":"joint_split","merged":"merged", "repeat":"fast_value_different",
}
SHARED = "--shared" in sys.argv
WINDOWS = "--windows" in sys.argv or SHARED
BUILDS = ("base","fast")
if WINDOWS:
    sys.argv.remove("--shared" if SHARED else "--windows")
    BUILDS += ("windows",)
    ROUTES.update(windows="windows_value_different",window_split="windows_value_split")
PAIRS = [("inline",b) for b in ("wrapper","direct","matched","client","joint",
                                "tuned","assembly","repeat")]+[
    ("split_inline",b) for b in ("split","split_rs","split_joint","merged")]+[
    ("wrapper","joint"),("direct","matched"),("direct","tuned")]


if WINDOWS:
    PAIRS = [("windows",b) for b in ("inline","matched","tuned","assembly")] + [
        ("window_split",b) for b in ("split_inline","merged","split_joint")]+[("inline","repeat")]


if SHARED:
    BUILDS += ("small","peer","both")
    ROUTES = {k:ROUTES[k] for k in ("matched","tuned","assembly","windows","window_split","merged")}
    ROUTES.update(small="small_value_split",peer="peer_value_split",both="both_value_split",
                  aligned="both_value_different",bounded="bounded",repeat="peer_value_split")
    PAIRS = [("small","window_split"),("peer","small"),("peer","window_split"),
             ("both","peer"),("both","window_split"),("bounded","merged"),("peer","repeat")]
    PAIRS += [(a,b) for a in ("peer","both") for b in ("merged","bounded")]
    PAIRS += [("aligned",b) for b in ("windows","matched","tuned","assembly")]

TRIALS = range(2*len(ROUTES))


def shared_source(name, scan, client):
    if name in ("small","peer","both"):
        client = change(client, "if a.len==0:", "if a.len<4:")
    if name in ("peer","both"):
        client = change(client, "  let head=", "  let peer=b.take(a.len)\n  let head=")
        client = change(change(client, "b:b.take(", "b:peer.take("), "b:b.tail(", "b:peer.tail(")
    if name=="both":
        scan = change(scan, "  if a.len==4: return odd(a:,b:)",
                      "  let peer=b.take(a.len)\n  if a.len==4: return odd(a:,b:peer)")
        scan = change(change(scan, "b.take(len)", "peer.take(len)"), "b.tail(len)", "peer.tail(len)")
    return scan,client


def benchmark():
    src = driver()
    start = src.index("static const Arm arms")
    src = src[:start]+"\n".join("extern Pair "+n+"(Slice, Slice);" for n in
                                 dict.fromkeys(ROUTES.values()))+"""
static const Arm arms[] = {
"""+"".join('    {"'+a+'", '+n+', 0},\n' for a,n in ROUTES.items())+src[src.index("};\nenum { N"):]
    src = change(src, "int main(", """__attribute__((noinline))
static Pair floor_call(Slice x, Slice y) {
    return (Pair){0, x.len + (uint64_t)y.len};
}

int main(""")
    start = src.index("    unsigned sizes[] = {32, 512")
    src = src[:start]+"    unsigned sizes[] = {"+", ".join(map(str,SIZES))+"""};
    for (unsigned k=0; k<sizeof(sizes)/sizeof(*sizes); ++k) {
        unsigned bytes = sizes[(k+trial)%(sizeof(sizes)/sizeof(*sizes))];
"""+src[src.index("        Slice x =",start):]
    # Keep indirect dispatch and accumulation in the same timed loop.
    return change(src, "        for (int j = 0; j < N; j++) {", """        Arm empty = {"floor", floor_call, 0};
        printf("%u,floor,%.6f\\n", bytes, measure(empty,x,y,262144,x.len+y.len));
        for (int j = 0; j < N; j++) {""")

def compile_k(w, name, image=None):
    d = w/name
    if image is None:
        d.mkdir()
        scan = (HERE/"tile.lsrk").read_text().split("pub fn scan(")[0]+(HERE/"dual.in").read_text()
        if name in ("windows","small","peer","both"):
            scan = scan[:scan.index("  let remaining=")]+(HERE/"windows.in").read_text()
        client = (HERE/"pixels.lsrk").read_text()+"\n"+(HERE/"client.in").read_text()
        scan,client = shared_source(name,scan,client)
        (d/"tile.lsrk").write_text(scan)
        (d/"pixels.lsrk").write_text(client)
    out = "native" if image is None else "linked"
    flags = ["--require-linked-entries",image] if image else []
    if name!="base":
        flags += ["--inline-edge","value:pixels.different=value:tile.scan,value:pixels.split=value:tile.scan",
                  "--require-loop-words","pixels.value_different=tile.pair+tile.pair@inner:41",
                  "--require-object-leaf","pixels.value_split,tile.value_scan"]
    else:
        flags += ["--require-object-leaf","tile.value_scan"]
    caller = "pixels.different,pixels.split" if SHARED and name in ("peer","windows") else "pixels.different"
    text = run(d,os.environ["LASER"],"build","pixels.lsrk","--release","--json","--prove-asm",
               "--asm-only","tile.pair,tile.odd,tile.total","--emit-caller",caller,
               "--codegen-group","tile,pixels","--value-result","pixels.different,pixels.split,tile.scan",
               "--value-calls","--symbol-prefix",name+"_",*flags,
               "--emit-abi",out,"--static-lib",out+"/lib.a")
    j = json.loads(text)
    assert not j["caller_verified"] and not j["linked_verified"]
    m = j["native"]
    assert len(m["value_sites"])==3
    if name!="base":
        assert [e["value_assignments"] for e in m["inline_edges"]]==[1,2]
        q = m["loop_words"]
        assert q["limit"] is None and q["inner"]["instructions"]==41
        assert [p["instructions"] for p in q["packets"]]==[16,16]
        print("inner",q["inner"]["instructions"],"enclosing",q["instructions"])
    if image:
        assert digest(d/"native/lib.a")==digest(d/"linked/lib.a")
        rows = m["linked_entries"]["entries"]
        assert len(rows)==(3 if name!="base" else 1)
        assert all(row["policy"]=="call_free" for row in rows)
    return d/out/"lib.a"

# Align the hot loops for the direct entrants. Other clients still
# call their workers. Locate and inspect those branches in each executable.
LEAVES = {
    "fast/native/lib.a":["fast_value_different","fast_value_split","fast_value_scan"],
    "base/native/lib.a":["base_value_scan"],
    "plain_worker.o":["dual_rs","tuned"],
}
if WINDOWS:
    LEAVES["windows/native/lib.a"] = ["windows_value_different","windows_value_split","windows_value_scan"]
EXTRA = ["client","joint_client","joint_dual_rs","split","joint_split","guarded_dot",
         "HammingDistance_NEON_DotProd","merged","base_value_different","base_value_split","floor_call"]


if SHARED:
    EXTRA.append("bounded")
    for name in ("small","peer","both"):
        LEAVES[name+"/native/lib.a"] = [name+"_value_"+s for s in ("different","split","scan")]


def inspect(w, image, objects, out):
    linked_words = base.symbols(w,image,objects)
    address = {"_"+k:x[0] for k,x in linked_words.items()}
    for k,(_,words) in objects.items():
        assert words==linked_words[k][1], k
    listing = run(w,"llvm-objdump","-d","--disassemble-symbols="+",".join("_"+k for k in EXTRA),image)
    blocks = re.split(r"(?m)^([0-9a-f]+) <([^>]+)>:\n", listing)
    calls = {}
    for a,name,body in zip(blocks[1::3],blocks[2::3],blocks[3::3]):
        address[name]=int(a,16)
        calls[name]=[int(s,16) for s in re.findall(r"\bbl\s+0x(\w+)",body)]
    assert len(address)==len(objects)+len(EXTRA)
    assert not calls["_merged"]
    if SHARED:
        assert not calls["_bounded"]
    for client,worker,n in [
        ("base_value_different","base_value_scan",1),("base_value_split","base_value_scan",1),
        ("client","dual_rs",1),("split","dual_rs",2),
        ("joint_client","joint_dual_rs",1),("joint_split","joint_dual_rs",1),
        ("guarded_dot","HammingDistance_NEON_DotProd",1),
    ]:
        assert calls["_"+client]==[address["_"+worker]]*n, (client,calls["_"+client])
    linked.inspect(w/image,dict(address),out=out)
    return address


def assemble(w):
    objects = {}
    for path,names in LEAVES.items():
        objects.update(base.symbols(w,path,names))
    assert objects["base_value_scan"][1]==objects["fast_value_scan"][1]
    heads = {k:loop(words) for k,(_,words) in objects.items()}
    pins = re.findall(r"0x([0-9a-f]{8})", (HERE/"tile.lsrk").read_text().split("// Combining")[0])
    assert len(pins)==16
    for name,head in heads.items():
        if "_value_" not in name:
            continue
        words = objects[name][1]
        hits = [i for i in range(len(words)) if words[i:i+16]==pins]
        assert hits==[head+2,head+20] and words[head+40]=="54fffb08", (name,head,hits)
    print("heads",heads)
    files = {}
    with (w/"spans.csv").open("w") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for order in ORDERS:
            names = list(objects)
            rest = EXTRA[:]
            if order=="last":
                names.reverse()
                rest.reverse()
            for i in LINKS:
                pads = [".text",".subsections_via_symbols"]
                layout = []
                gap = 1+4*i
                for j,name in enumerate(names):
                    pad = "_space"+str(j)
                    layout.extend([pad,"_"+name])
                    pads += [".globl "+pad, ".no_dead_strip "+pad, pad+":", ".space "+str(4*gap)]
                    if j+1<len(names):
                        gap = (heads[name]-len(objects[name][1])-heads[names[j+1]])%16 or 16
                (w/"spaces.s").write_text("\n".join(pads)+"\n")
                (w/"placement").write_text("\n".join(layout+["_"+k for k in rest])+"\n")
                exe = order+str(i)
                # Shared times fewer arms but still audits the original objects.
                retain = ["-Wl,-u,_fast_value_split,-u,_base_value_scan"] if SHARED else []
                run(w,"clang","-Wl,-order_file,placement",*retain,"spaces.s","driver.o",*LEAVES,
                    "plain_entry.o","joint.o","yuv.o","-o",exe)
                addresses = inspect(w,exe,objects,out)
                assert names==sorted(names,key=lambda k:addresses["_"+k])
                positions = [addresses["_"+name]+4*heads[name] for name in names]
                assert len({n%64 for n in positions})==1, positions
                result = run(w,w/exe).strip()
                assert result=="3490 cases", result
                print(exe,result,*map(hex,positions))
                files[exe] = digest(w/exe)
    check_size(w)
    # Repeat the compiler's independent linked check and require the
    # regenerated archive to agree with the actual input to the linker.
    for name in BUILDS:
        compile_k(w,name,w/"first0")
    files["spans.csv"]=digest(w/"spans.csv")
    (w/"objects.json").write_text(json.dumps(files,indent=2)+"\n")


def check_size(w):
    # Precommitted limits per client plus its worker. Also show
    # the combined cost of keeping both clients.
    with (w/"spans.csv").open() as f:
        rows = list(csv.DictReader(f))
    def extent(name):
        selected = [r for r in rows if r["symbol"]=="_"+name]
        assert len(selected)==8
        n, = {int(r["bytes"]) for r in selected}
        return n
    n = extent("base_value_scan")
    assert extent("fast_value_scan")==n
    baseline, directed = n,n
    for name in ("different","split"):
        a = extent("base_value_"+name)
        b = extent("fast_value_"+name)
        print(name,"base",a,"directed",b,"growth",b-a,"worker",n)
        assert b-a<=n and b+n<=2*(a+n)
        baseline+=a
        directed+=b
    print("both clients plus one worker",baseline,directed)


def prepare(w,yuv):
    w.mkdir()
    for name in BUILDS:
        compile_k(w,name)
    prepare_timing(w,yuv)


def prepare_timing(w,yuv):
    controls(w,yuv)
    (w/"run.c").write_text(benchmark())
    run(w,"clang","-mcpu=native","-O3","-Wall","-Wextra","-Werror","-c","run.c","-o","driver.o")
    assemble(w)

def measure(w):
    ids = json.loads((w/"objects.json").read_text())
    jobs = [(o,i) for o in ORDERS for i in LINKS]
    assert set(ids)=={o+str(i) for o,i in jobs}|{"spans.csv"}
    for f,sha in ids.items():
        assert digest(w/f)==sha
    rng = random.Random(146)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,bytes,arm,ns",file=out)
        for t in rng.sample(list(TRIALS),len(TRIALS)):
            for o,i in rng.sample(jobs,len(jobs)):
                rows = run(w,w/(o+str(i)),str(t)).splitlines()
                assert len(rows)==len(SIZES)*(len(ROUTES)+1)
                for row in rows:
                    print(o,i,t,row,sep=",",file=out)
    ids["samples.csv"]=digest(w/"samples.csv")
    (w/"objects.json").write_text(json.dumps(ids,indent=2)+"\n")


def report(w):
    ids = json.loads((w/"objects.json").read_text())
    for name in ("spans.csv","samples.csv"):
        assert digest(w/name)==ids[name]
    cells = {}
    with (w/"samples.csv").open() as f:
        for r in csv.DictReader(f):
            key = int(r["bytes"]),r["order"],int(r["link"]),int(r["trial"])
            cell = cells.setdefault(key,{})
            ns = float(r["ns"])
            assert r["arm"] not in cell and 0<ns<float("inf")
            cell[r["arm"]]=ns
    assert len(cells)==len(SIZES)*len(ORDERS)*len(LINKS)*len(TRIALS)
    print("bytes,order,a,b,a_ns,b_ns,floor_ns,delta_ns,ratio,lo,hi,link0,link1,link2,link3")
    for n in SIZES:
        for o in ORDERS:
            data = [[cells[n,o,i,t] for t in TRIALS] for i in LINKS]
            assert all(s.keys()==set(ROUTES)|{"floor"} for row in data for s in row)
            times = {a:median(s[a] for row in data for s in row) for a in (*ROUTES,"floor")}
            for a,b in PAIRS:
                diff = median(median(s[a]-s[b] for s in row) for row in data)
                placements = [median(s[a]/s[b] for s in row) for row in data]
                values = [times[a],times[b],times["floor"],diff,*ratio(data,a,b),*placements]
                print(n,o,a,b,*(f"{k:.5f}" for k in values),sep=",")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)<3:
        raise SystemExit("boundary.py [--windows | --shared] prepare DIR LIBYUV | measure DIR | report DIR")
    args = [Path(path).resolve() for path in sys.argv[2:]]
    {"prepare":prepare,"measure":measure,"report":report}[sys.argv[1]](*args)

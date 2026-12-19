"""LLP 0049.017.013.002. Development replay only, no selection authority for the caller."""
import argparse
import json
import os
import re
from pathlib import Path
import subprocess as sp
import tempfile
from time import monotonic

from blake3 import blake3
from emit import emit
from graph import Graph, Refusal, require
from proofs import check, compile_lean, prepare

here = Path(__file__).resolve().parent
repo = here.parents[3]
loops = here.parent / "loops"
model = repo / "crates/laser-cli/src/prove_asm/entry"
target = Path(os.environ.get("CARGO_TARGET_DIR", repo / "target")).resolve() / "debug"
compiler = Path(os.environ.get("LASER_ENTRY_COMPILER", target / "laser")).resolve()
os.environ["ELAN_TOOLCHAIN"] = (repo / "lean/LaserCheck/lean-toolchain").read_text().strip()
out = Path(tempfile.mkdtemp(prefix="entry-flow."))
print(out, flush=True)

rust = ["rustc", "--edition", "2024", "-C", "target-cpu=native", "-O",
        "-L", f"dependency={target}/deps"]
for lib in ("laser_ir", "laser_pilot", "laser_syntax"):
    rust.extend(["--extern", f"{lib}={target}/lib{lib}.rlib"])


def run(cmd, label, *, dest=out, fail=None):
    start = monotonic()
    p = sp.run(cmd, cwd=out, capture_output=True, text=True, timeout=120,
               env=dict(os.environ, OUT_DIR=str(dest)))
    if fail is not None:
        require(p.returncode and fail in p.stderr, f"expected {fail}: {p.stderr[:500]}")
    else:
        require(not p.returncode, f"{label}: {p.stderr[:700]}")
    print(label, round(monotonic()-start, 3), flush=True)
    return p.stdout


def digest(path):
    return blake3(path.read_bytes()).hexdigest()


def select(source, machine, grant, folder, image=None, fail=None):
    dest = folder / source
    path = out / (source+".lsrk")
    body = out / (machine+".lsrm")
    cmd = [compiler, "build", path, "--release", "--prove-asm",
           "--machine-entry", body, "--emit-abi", dest, "--static-lib", dest / "lib.a", "--json"]
    if grant:
        cmd.extend(["--commute-edits", grant])
    if image:
        cmd.extend(["--require-linked-entries", image])
    result = run(cmd, f"{folder.name}/{source}", fail=fail)
    if fail:
        require(not dest.exists(), "output on refusal")
        return
    row = json.loads(result)
    require(row == json.loads((dest / "selection.json").read_text()), "changed report")
    symbol = "_laser_"
    if grant:
        view, n = grant.split(":")
        require(row["commute"] == {"view":view,"range":int(n)}, "scope")
        symbol += f"commute{n}_{view}_"
    else:
        require("commute" not in row, "unauthorized relaxation")
    require(row["function"] == f"{source}.{source}" and row["symbol"] == symbol+source, "identity")
    require(row["runtime_binding_verified"] is False, "unexpected guarantee")
    for key, item in [("source",path),("machine",body),("proof",dest/"selection.lean"),
                      ("archive",dest/"lib.a")]:
        require(digest(item)==row[key+"_blake3"], "stale source or selection")
    if image:
        link = row["linked"]
        data = b"".join(n.to_bytes(4,"little") for n in row["words"])
        pos = link["file_offset"]
        require(digest(image) == link["image_blake3"] and
                image.read_bytes()[pos:pos+len(data)] == data, "linked words")
    return row


def scale():
    # Synthetic. The closed graph family has 2^k potential call paths.
    # Each condition tests the previous return so joins really differ.
    for k in (1,4,8,12,16):
        logical = ["region x","region y","word v","leaf brighten","leaf sweep","0 return v"]
        plan = []
        for j in range(k):
            b = j*3
            logical.extend([f"{b+1} call v brighten x v {b}", f"{b+2} call v sweep y v {b}",
                            f"{b+3} branch v {b+1} {b+2}"])
        for j in reversed(range(k)):
            plan.extend([f"d{j+1} branch v x{j} y{j}", f"y{j} call v sweep y v d{j}",
                         f"x{j} call v brighten x v d{j}"])
        plan.append("d0 return v")
        start = monotonic()
        g = Graph("\n".join(logical), "\n".join(plan))
        print("diamonds", k, len(g.source), sum(len(x.edges) for x in g.source),
              2**k, round(monotonic()-start,6), "refused", g.negative(), flush=True)
        check(out, "Diamonds"+str(k), rows, g)
        if k == 1:
            # Both arms agree on the shape but only one defines z.
            w = "\n".join(logical).replace("return v","return z").replace("call v brighten","call z brighten")
            p = "\n".join(plan).replace("return v","return z").replace("call v brighten","call z brighten")
            try:
                Graph(w,p)
            except Refusal as err:
                require("undefined" in str(err),"wrong join reason")
            else:
                raise Refusal("accepted missing definition")


def targets(image, addresses):
    # Disassemble only the timed K path. The independent selector
    # already compared the backings of the numerical destinations.
    symbols = run(["nm",image],"symbols")
    entry, = [line.split()[-1] for line in symbols.splitlines() if "client3runKh0_" in line]
    asm = run(["llvm-objdump","-d","--no-show-raw-insn","--disassemble-symbols="+entry,image],
              "timed calls")
    (image.parent/"timed.txt").write_text(asm)
    require(not re.search(r"\bblr\b",asm), "unresolved indirect call")
    direct = re.findall(r"\bbl\s+0x([0-9a-f]+) <(_laser_[^>]+)>",asm)
    require({sym:int(pc,16) for pc,sym in direct}==addresses,"different timed targets")
    print("direct",len(direct),{s:hex(addr) for s,addr in addresses.items()},flush=True)


def client(name, graph, order):
    dest = out / f"{name}-{order}"
    dest.mkdir()
    image = dest / "client"
    (dest/"caller.rs").write_text(emit(graph,rows,name))
    (dest/"independent.rs").write_bytes((out/(name+".rs")).read_bytes())
    links = [out/n/"lib.a" for n in choices]
    links.insert(0,out/"control.o")
    links = links[order:]+links[:order]
    run([*rust,here/"client.rs",*[f"-Clink-arg={x}" for x in links],"-o",image],
        "client link "+dest.name,dest=dest)
    addresses={}
    for leaf, row in zip(choices,rows):
        evidence = select(leaf,*choices[leaf],dest,image)
        require(dict(evidence,linked=None) == row, "archive and linked selection differ")
        if leaf in graph.leaves:
            addresses[row["symbol"]]=int(evidence["linked"]["address"],16)
    targets(image,addresses)
    print(run([image,out/(name+".lsrk")],"execute "+dest.name).strip(),flush=True)
    if not order:
        wrong=dest/"wrong"
        wrong.mkdir()
        # Same ABI, alignment, extent and behavior. Change the register.
        body=(out/(choices["sweep"][0]+".lsrm")).read_text()
        (out/"other.lsrm").write_text(body.replace("w5","w6").replace("x5","x6"))
        select("sweep","other",None,wrong,image,"differs at word")
    return image


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("callers",nargs="+")
parser.add_argument("--orders",type=int,choices=[1,2,3],default=1)
parser.add_argument("--alternate",action="store_true")
parser.add_argument("--scale",action="store_true")
args=parser.parse_args()
# The two independently chosen controls and the explicit build grant.
choices={"brighten":("retain","cells:1"), "sweep":("sweep",None)}
if args.alternate:
    choices={"brighten":("brighten","cells:1"), "sweep":("deep",None)}
require(all(n.isidentifier() and n.isascii() and n not in choices for n in args.callers),"caller")
files=[loops/(n+".lsrk") for n in [*args.callers,*choices]]
files+=[loops/(n+ext) for n in args.callers for ext in (".flow",".rs")]
files+=[loops/(n+".lsrm") for n in ("retain","sweep","deep","brighten")]
snapshot={}
for file in files:
    require(file.stat().st_size<=262144,"input size")
    copy=out/file.name
    copy.write_bytes(file.read_bytes())
    snapshot[copy]=digest(copy)
snapshot[compiler]=digest(compiler)
engine={f:digest(f) for ext in ("*.py","*.rs","*.lean") for f in here.glob(ext)}
print("engine",blake3(json.dumps({f.name:h for f,h in engine.items()},sort_keys=True).encode()).hexdigest(),
      "compiler",snapshot[compiler],flush=True)
run([*rust,here/"project.rs","-o",out/"project"],"compile extractor")
run([*rust,here/"control.rs","--cfg","external_control","--crate-type=lib","--emit=obj",
     "-o",out/"control.o"],"compile Rust controls")
def check_inputs(name):
    folder=out/"negative"
    folder.mkdir()
    for n in [*choices,name]:
        file=out/(n+".lsrk")
        (folder/file.name).write_bytes(file.read_bytes())
    path=folder/(name+".lsrk")
    src=path.read_text()
    path.write_text(src.replace("edit left:", "left:",1))
    run([out/"project",path],"immutable region",fail="panicked")
    path.write_text(src)
    imported=folder/"sweep.lsrk"
    # Every public K function exports, even without an annotation.
    imported.write_text(imported.read_text().replace("@export_abi","").replace("pub fn","fn"))
    run([out/"project",path],"private export",fail="panicked")


graphs={}
for name in args.callers:
    text=run([out/"project",out/(name+".lsrk")],"extract "+name)
    (out/(name+".graph")).write_text(text)
    g=Graph(text,(out/(name+".flow")).read_text())
    g.bind(choices)
    graphs[name]=g
    print(name,"nodes",len(g.source),"edges",sum(len(x.edges) for x in g.source),
          "refused",g.negative(),flush=True)
check_inputs(args.callers[0])
rows=[select(n,*choice,out) for n,choice in choices.items()]
selected=[]
for n,row in zip(choices,rows):
    path=out/n/"selection.lean"
    snapshot[path]=row["proof_blake3"]
    snapshot[out/n/"lib.a"]=row["archive_blake3"]
    selected.append((path.read_text(),row))
prepare(out,model,selected)
for i,name in enumerate(["Base","Flow","Leaf0","Leaf1"]):
    path=out/(name+".olean")
    snapshot[path]=digest(path)
for i,(name,g) in enumerate(graphs.items()):
    code=check(out,"App"+str(i),rows,g)
    start,plan=code.split("def plan :",1)
    bad=re.sub(r"(\.call \d+ )([01]) ",lambda m:m[1]+str(1-int(m[2]))+" ",plan,count=1)
    require(bad!=plan,"mutation missed")
    altered=start+"def plan :"+bad
    compile_lean(out,"Refuse"+str(i),altered,reject="is false")
    if not i:
        mismatch=code.replace("0 0 1 Leaf0.ranges", "0 0 2 Leaf0.ranges",1)
        require(mismatch!=code,"missing range test")
        compile_lean(out,"Scope",mismatch,reject="Type mismatch")
        words=rows[1]["words"]
        swapped=code.replace("words = "+str(words),"words = "+str(rows[0]["words"]),1)
        require(swapped!=code,"missing word test")
        compile_lean(out,"Swap",swapped,reject="is false")
    for order in range(args.orders):
        client(name,g,order)
if args.scale:
    scale()
require(all(digest(p)==h for p,h in engine.items()),"changed engine")
require(all(digest(p)==h for p,h in snapshot.items()),"stale replay artifact")
(out/"costs.json").write_text(json.dumps({
    "compiler":snapshot[compiler],"toolchain":os.environ["ELAN_TOOLCHAIN"],
    "words":[len(r["words"]) for r in rows],
    "engine":{p.name:h for p,h in engine.items()},
    "snapshot":{str(p.relative_to(out)):h for p,h in snapshot.items() if p!=compiler}
},indent=2))
print("verified development graphs, host bridge remains trusted",flush=True)

"""Build actual exported terms, then replay independent clients on those terms."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
from time import perf_counter

HERE = Path(__file__).resolve().parent
BIT = HERE.parent / "bitmap/wide"
RGB = HERE.parent / "triples/ochre/selected"
sys.path.insert(0, str(BIT))
import boundary


def build(d, src, packet, roots, options, mode):
    flags = [] if mode == "base" else ["--emit-caller", roots]
    if mode == "open":
        flags.append("--open-calls")
    cmd = [os.environ["LASER"],"build",src,"--release","--json","--prove-asm",
           "--asm-only",packet,*flags,*options.split(),"--emit-abi",mode,
           "--static-lib",mode+"/lib.a"]
    start = perf_counter()
    record = json.loads(subprocess.check_output(cmd, cwd=d))
    print(d.name, mode, f"{perf_counter()-start:.3f}s")
    assert not record["caller_verified"] and not record["linked_verified"]
    (d/(mode+".json")).write_text(json.dumps(record, indent=2))
    if mode == "open":
        expected = roots.split(",")
        models = record["caller_model"]["roots"]
        assert [r["name"] for r in models] == expected
        for r in models:
            sites = r["open_calls"]["sites"]
            print(r["name"], [s["provider"] for s in sites])
            assert sites and [s["field"] for s in sites] == [f"site{i}" for i in range(len(sites))]
    return record["archive_blake3"], [m["mask_blake3"] for m in record["modules"]]


def compare(d, *args):
    base = build(d, *args, "base")
    for mode in ["closed", "open"]:
        assert build(d, *args, mode) == base
        assert (d/mode/"lib.a").read_bytes() == (d/"base/lib.a").read_bytes()
    print(d.name, sha256((d/"open/lib.a").read_bytes()).hexdigest(), "archive and masks agree")


def bitmap(d):
    d.mkdir()
    scan = (BIT/"tile.lsrk").read_text().split("pub fn scan(")[0]+(BIT/"dual.in").read_text()
    scan = scan[:scan.index("  let remaining=")]+(BIT/"windows.in").read_text()
    client = (BIT/"pixels.lsrk").read_text()+"\n"+(BIT/"client.in").read_text()
    scan, client = boundary.shared_source("peer", scan, client)
    (d/"tile.lsrk").write_text(scan)
    (d/"pixels.lsrk").write_text(client)
    compare(d, "pixels.lsrk", "tile.pair,tile.odd,tile.total", "pixels.split,tile.scan",
        "--codegen-group tile,pixels --value-result pixels.different,pixels.split,tile.scan "
        "--value-calls --symbol-prefix peer_ --inline-edge "
        "value:pixels.different=value:tile.scan,value:pixels.split=value:tile.scan "
        "--require-loop-words pixels.value_different=tile.pair+tile.pair@inner:41 "
        "--require-object-leaf pixels.value_split,tile.value_scan")


def rgb(d):
    d.mkdir()
    client = (RGB/"client.lsrk").read_text()
    patch = (RGB/"patch.lsrk").read_text()
    roots = "client.score,patch.plain"
    if d.name == "narrow":
        client = client.replace("pub fn score", (HERE/"triple.in").read_text()+"\n\npub fn score")
        client = client.replace("dc=plain", "dc=triple")
    if d.name in ("relay", "local"):
        via = """fn forward(a:Slice[u32], b:Slice[u32])->u64:
  facets no_gc, fuel
  certify no_alloc
  return plain(a:,b:)
"""
        imp, rest = client.split("\n",1)
        if d.name == "relay":
            (d/"via.lsrk").write_text(imp+"\n\npub "+via)
            imp = 'from "via.lsrk" import forward'
            roots = "patch.plain,client.score,via.forward"
        else:
            imp += "\n\n"+via
        client = imp+"\n"+rest.replace("=plain(", "=forward(")
        patch = "fn earlier(x:u64)->u64:\n  return x\n\n"+patch
    (d/"client.lsrk").write_text(client)
    (d/"patch.lsrk").write_text(patch)
    args = (d, "client.lsrk", "patch.product", roots)
    if d.name == "rgb":
        compare(*args, "--codegen-group patch,client --value-result patch.plain,client.score "
                "--value-calls --inline-edge value:client.score=value:patch.plain "
                "--require-object-leaf patch.value_plain,client.value_score --symbol-prefix fixed_")
    else:
        build(*args, "", "open")


def ibex(d):
    d.mkdir()
    source = HERE.parents[1]/"ibex3/bytecode/words.lsrk"
    (d/"words.lsrk").write_bytes(source.read_bytes())
    (d/"entry.lsrk").write_bytes((HERE/"entry.in").read_bytes())
    build(d,"entry.lsrk","words.count","entry.score,words.total,words.length","","open")


def proof(name):
    if name == "ibex":
        return (HERE/"Ibex.lean.in").read_text()
    if name == "bitmap":
        base = (BIT/"Pairing.lean.in").read_text().split("-- The only part depending")[0]
        return base + (HERE/"Bitmap.lean.in").read_text()
    s = (HERE/"Score.lean.in").read_text()
    if name == "narrow":
        start = s.index("  intro x y hx hy", s.index("theorem head_binding"))
        end = s.index("theorem correct",start)
        s = s[:start] + (HERE/"Narrow.lean.in").read_text() + "\n" + s[end:]
    return s


def check(d, tag, s, expected=None):
    file = d/(tag+".lean")
    file.write_text(s)
    start = perf_counter()
    p = subprocess.run(["lean","-j2","-DwarningAsError=true",file],
        cwd=HERE.parents[2]/"lean/LaserCheck", text=True, capture_output=True)
    log = p.stdout+p.stderr
    (d/(tag+".log")).write_text(log)
    if expected is None:
        assert not p.returncode and "sorryAx" not in log and "error:" not in log, log[-1400:]
        marker = "Paired.replace_split" if d.name == "bitmap" else "Triples.correct"
        if d.name == "ibex":
            marker = "Ibex.selected"
        if tag in ("alias","exchanged"):
            marker = "AliasControl.close"
        assert marker in log
    else:
        assert p.returncode and expected in log and "error:" in log, log[-1500:]
    print(d.name, tag, "rejected" if expected else "proved", f"{perf_counter()-start:.3f}s")


def replace(s, before, after):
    assert s.count(before) == 1, before
    return s.replace(before,after)


def control(d):
    # Both ordinary closed bindings should pass. A closed binding cannot
    # distinguish interchanging equal operations. No result proof here.
    t = (HERE/"Alias.lean.in").read_text()
    for tag, mirror in [("alias", t), ("exchanged", t.replace("p ← h", "p ← r").replace("q ← r","q ← h"))]:
        check(d,tag,(d/"closed/caller.lean").read_text()+mirror)


def prove(d):
    src = (d/"open/caller.lean").read_text()
    extra = proof(d.name)
    check(d,"client",src+extra)
    if d.name == "bitmap":
        prefix,part = src.split("namespace Open.M_tile.F_scan\n")
        wrong = replace(part,"run.site1 ","run.site2 ")
        check(d,"badTurn",prefix+"namespace Open.M_tile.F_scan\n"+wrong+extra,"Tactic `rfl` failed")
        return
    if d.name != "rgb":
        return
    control(d)
    key = "namespace Open.M_client.F_score\n"
    base, body = src.split(key)
    # Neither swap nor merge affects the binding to identical providers.
    # Require rejection by the independent equation itself.
    for tag, a,b,reason in [
        ("merge","run.site0 v4 v5","run.site1 v4 v5","unsolved goals"),
        ("wrongView","run.site0 v4 v5","run.site0 v4 v4","unsolved goals"),
        ("fuel","site1 := fn0_1 run fuel","site1 := fn0_1 run 0","closed run fuel"),
        ("wrongWidth","let v6 : Word ← run.site0 (BitVec.ofNat 64 v4)",
         "let v6 : Word ← run.site0 (BitVec.ofNat 64 (v4 % 256))","closed run fuel"),
        ("guard","requireTrue (decide (v0.length = v1.length))","pure ()","closed run fuel"),
        ("residue","requireTrue (decide ((← modulo v0.length (3 : Nat)) = (0 : Nat)))",
         "pure ()","closed run fuel"),
    ]:
        wrong = body.replace(a,b,1)
        assert wrong != body
        check(d,tag,base+key+wrong+extra,reason)
    swapped = body.replace("run.site0 v4","run.site1 v4").replace("run.site1 v8","run.site0 v8")
    check(d,"swap",base+key+swapped+extra,"unsolved goals")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("run with assertions")
    root = Path(sys.argv[2]).resolve()
    for name in ("rgb","narrow","local","relay","bitmap","ibex"):
        d = root/name
        if sys.argv[1] == "build":
            {"bitmap":bitmap, "ibex":ibex}.get(name,rgb)(d)
        elif sys.argv[1] == "prove":
            prove(d)
        else:
            raise SystemExit("replay.py build|prove directory")

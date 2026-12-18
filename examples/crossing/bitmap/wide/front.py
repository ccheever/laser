"""Issue all four bitmap loads before arithmetic. See LLP 0049.016.006."""
import json
import hashlib
from pathlib import Path
import re
import sys

from aligned import controls, link, loop, measure, report, LINKS, ORDERS, TRIALS
from trial import HERE, build, base, run

sys.path.insert(0, str(HERE.parents[1]/"pyramid"))
import linked

ENTRIES = {"front/native/lib.a":["front_value_different"],
           "wide/native/lib.a":["wide_value_different"],
           "both.o":["early_rs","matched","tuned"]}
ARMS = ["front","wide","early_rs","matched","tuned","repeat"]
PAIRS = [("front",b) for b in ("wide","matched","tuned","repeat")]+[("wide","matched")]


FOUR = "--four" in sys.argv
DOUBLE = "--dual" in sys.argv or FOUR
EXTRA = ()
if DOUBLE:
    sys.argv.remove("--four" if FOUR else "--dual")
    ENTRIES = {"dual/native/lib.a":["dual_value_scan"], **ENTRIES}
    EXTRA = ("dual_value_different",)
    ARMS = ["dual","front","wide","early_rs","matched","tuned","wrapper","repeat"]
    PAIRS = [("dual",b) for b in ("wide","matched","tuned","repeat")]+[
        ("wrapper",b) for b in ("dual","tuned")]
    TRIALS = range(32)


if FOUR:
    ENTRIES = {"four/native/lib.a":["four_value_scan"], **ENTRIES}
    ENTRIES["both.o"] += ["dual_rs","four_rs"]
    ARMS = ["four", *ARMS[:-2], "dual_rs", "four_rs", *ARMS[-2:]]
    PAIRS = [("four",b) for b in ("dual","four_rs","tuned","repeat")] + [
        ("dual","dual_rs"), ("dual","tuned"), ("four_rs","dual_rs")]


def doubled(w, name, image=None):
    import os
    d = w/name
    selected = "tile.pair,tile.odd,tile.total"
    if name=="four":
        selected += ",tile.more_pair,tile.more_total"
    if not image:
        d.mkdir()
        (d/"pixels.lsrk").write_bytes((HERE/"pixels.lsrk").read_bytes())
        src = (HERE/"tile.lsrk").read_text().split("pub fn scan(")[0]
        if name=="four":
            # Only unpinned inline blocks admit simultaneous bindings.
            # Check both encodings against the original pins below.
            for helper in ("pair","total"):
                at = src.index(" words 0x", src.index("fn "+helper+"("))
                binding = f"\n  unsafe asm arm64 bind more_{helper}(v0=v16,v1=v17)"
                src = src[:at]+binding+src[src.index("\n",at):]
        src += (HERE/(name+".in")).read_text()
        (d/"tile.lsrk").write_text(src)
    out = "linked" if image else "native"
    extra = ["--require-linked-entries",image] if image else []
    result = run(d,os.environ["LASER"],"build","pixels.lsrk","--release","--json",
                 "--prove-asm","--asm-only",selected,
                 "--emit-caller","pixels.different","--require-object-leaf","tile.value_scan",
                 "--symbol-prefix",name+"_","--codegen-group","tile,pixels",
                 "--value-result","pixels.different,tile.scan","--value-calls",
                 "--emit-abi",out,"--static-lib",out+"/lib.a",*extra)
    j = json.loads(result)
    assert not j["caller_verified"] and not j["linked_verified"]
    assert sorted(j["selected"])==sorted(selected.split(","))
    if image:
        assert j["native"]["linked_entries"]["entries"][0]["symbol"]=="_"+name+"_value_scan"
        assert digest(d/"native/lib.a")==digest(d/"linked/lib.a")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def prepare(w):
    w.mkdir()
    for name in ("front","wide"):
        build(w, name)
    if DOUBLE:
        doubled(w, "dual")
    if FOUR:
        doubled(w, "four")
    assemble(w)


def counterexample(w):
    # Repeat the fourth load into the first half's registers. A complete
    # input, a valid footprint and a matching clobber mask isolate the
    # lost value. A failed proof search would not show disagreement.
    proof = (w/"front/native/tile.selection.lean").read_text()
    witness = """
namespace Laser.Machine
def wrong : Program := {packet0 with
  vWrites := 255
  code := packet0.code.map fun word =>
    match word with
    | 0xad417c50 => 0xad411444
    | 0x6e301cc6 => 0x6e241cc6
    | 0x6e3f1ce7 => 0x6e251ce7
    | _ => word}
def exampleWords : List Word := List.replicate 12 0 ++ [1] ++ List.replicate 7 0
#guard disagrees wrong exampleWords
#guard !disagrees packet0 exampleWords
end Laser.Machine
"""
    (w/"Lost.lean").write_text(proof+witness)
    toolchain = HERE.parents[3]/"lean/LaserCheck/lean-toolchain"
    (w/"lean-toolchain").write_bytes(toolchain.read_bytes())
    run(w,"lean","-DwarningAsError=true","Lost.lean")
    print("one-bit witness confirmed for overwritten input")


def assemble(w):
    counterexample(w)
    controls(w, ENTRIES, ARMS, EXTRA)
    link(w, ENTRIES)
    objects = {}
    for path,names in ENTRIES.items():
        objects.update(base.symbols(w,path,names))
    name = "front_value_different"
    raw = objects[name][1]
    step = loop(raw)
    pins = re.findall(r"0x([0-9a-f]{8})", (HERE/"front.lsrk.in").read_text())
    assert len(pins)==16 and pins==raw[step:step+16]
    # Inspect the actual work between the packet and its next iteration.
    # The same pointer increments and count test must follow both.
    old = objects["wide_value_different"][1]
    assert raw[:step] == old[:step] and raw[step+16:] == old[step+16:]
    assert raw[step+16:step+21] == ["91010042","91010000","51002231","71001e3f","54fffd88"]
    print(name, "inner loop", *raw[step:step+21])
    if DOUBLE:
        doubled(w, "dual", w/"aligned_first0")
        raw = objects["dual_value_scan"][1]
        step = loop(raw)
        pins = re.findall(r"0x([0-9a-f]{8})", (HERE/"tile.lsrk").read_text().split("// Combining")[0])
        assert len(pins)==16
        assert raw[step+2:step+18]==pins and raw[step+20:step+36]==pins
        assert raw[step+40]=="54fffb08"  # b.hi to step
        print("dual_value_scan", "inner loop", *raw[step:step+41])
    if FOUR:
        doubled(w, "four", w/"aligned_first0")
        four = objects["four_value_scan"][1]
        at = loop(four)
        # Only the two UADALP destinations should change inside this loop.
        expected = raw[step:step+41]
        assert expected[33]=="6e206840" and expected[35]=="6e206861"
        expected[33], expected[35] = "6e206850", "6e206871"
        assert four[at:at+41]==expected
        print("four_value_scan", "inner loop", *expected)
    images = {}
    with (w/"spans.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for order in ORDERS:
            for i in LINKS:
                exe = "aligned_"+order+str(i)
                table = base.symbols(w,exe,objects)
                addresses = {"_"+n:a for n,(a,_) in table.items()}
                if DOUBLE:
                    wrapper = run(w,"llvm-objdump","-d","--disassemble-symbols=_dual_value_different",exe)
                    calls = re.findall(r"\bbl\s+0x(\w+)", wrapper)
                    assert [int(a,16) for a in calls]==[addresses["_dual_value_scan"]]
                    origin, = re.findall(r"(?m)^(\w+) <_dual_value_different>:",wrapper)
                    addresses["_dual_value_different"]=int(origin,16)
                linked.inspect(w/exe,addresses,out=out)
                images[exe] = digest(w/exe)
    (w/"objects.json").write_text(json.dumps(images,indent=2)+"\n")


def collect(w):
    images = json.loads((w/"objects.json").read_text())
    assert len(images) == 8
    for name,sha in images.items():
        assert digest(w/name)==sha
    measure(w, ARMS, TRIALS)
    for name in ("aligned.csv", "spans.csv"):
        images[name] = digest(w/name)
    (w/"objects.json").write_text(json.dumps(images,indent=2)+"\n")


def replay(w):
    images = json.loads((w/"objects.json").read_text())
    for name in ("aligned.csv","spans.csv"):
        assert digest(w/name)==images[name]
    report(w/"aligned.csv", ARMS, PAIRS, TRIALS)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("front.py [--dual|--four] prepare|measure|report DIRECTORY (assertions required)")
    {"prepare":prepare,"measure":collect,"report":replay}[sys.argv[1]](Path(sys.argv[2]).resolve())

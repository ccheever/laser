"""One change per build. Only a concrete vector mismatch kills a mutant."""
import os
import subprocess
from pathlib import Path

S = Path(os.environ["S"])
work = S/"mutation"
work.mkdir(exist_ok=True)
source = (S/"route.lsrk").read_text()
seeds = [
    (name, f"if mode=={i}: v=loc_", f"if mode==99: v=loc_")
    for i,name in enumerate(("canonical","component","incoming","fragment","search",
                             "protocol","segment","fragment-id","decode"))
] + [
    ("ascii", "i: i, h: h)\n  if c<128: return 1", "i: i, h: h)\n  if c<128: return 9"),
    ("json-control", "if c<32:\n      let ignored206", "if c<10:\n      let ignored206"),
    ("params-order", "i: mid*2, h: h), b: key, h: h)==0", "i: mid*2, h: h), b: key, h: h)==1"),
    ("params-replace", "return old\n  let ignored189", "return 0\n  let ignored189"),
    ("entry-location", "v: 35, edit h: h), a: frag", "v: 63, edit h: h), a: frag"),
    ("pattern", "bad=bad or not rtPatternValid", "bad=bad or rtPatternValid"),
    ("duplicate", 'b"duplicate route "', 'b"ambiguous route "'),
    ("parent", "if p>=n or rtFind", "if p>n or rtFind"),
    ("domain", "if domain!=0 and not rtHas", "if false and not rtHas"),
    ("shadow", "if rtShadow(t:", "if false and rtShadow(t:"),
    ("trie", "if i<best and rtAccept", "if false and rtAccept"),
    ("visit-count", "ignored52=rtTick(t: t, slot: 10", "ignored52=rtTick(t: t, slot: 9"),
    ("fallback", "if not fallback: return RT_NONE", "if true: return RT_NONE"),
    ("path-arity", "if n!=rtLen(a: args", "if n==rtLen(a: args"),
    ("context", "if idx!=RT_NONE and rtFlag", "if false and rtFlag"),
    ("ancestry", "while current!=root and not fallback:", "while current!=root and fallback:"),
    ("open", "if reuse:\n", "if false:\n"),
    ("exhaustion", "if n>=RT_LIMIT:", "if n>RT_LIMIT:"),
    ("replace", "if rtSameEntity(old:", "if false and rtSameEntity(old:"),
    ("identity-query", "if not rtEq(a: before, b: after", "if false and not rtEq(a: before, b: after"),
    ("go", 'if rtIs(a: verb, s: b"go"', 'if rtIs(a: verb, s: b"gone"'),
    ("back", "rtCut(a: s, n: n-1", "rtCut(a: s, n: n"),
    ("reselect", "rtCut(a: rtSelected(r: r, h: h), n: 1", "rtCut(a: rtSelected(r: r, h: h), n: 2"),
    ("reset", 's: b"reset", h: h): draft=', 's: b"wrong", h: h): draft='),
    ("rooted", "if rooted:\n", "if false:\n"),
    ("dismiss", "if kind==1 or kind==2:\n        let ignored259", "if kind==2:\n        let ignored259"),
    ("dismiss-group", "ignored249=rtCut(a: s, n: i,", "ignored249=rtCut(a: s, n: i+1,"),
    ("rollback", "if msg==0:\n      current=draft", "if true:\n      current=draft"),
    ("restore", "restored router has no tabs", "restored router has no tab"),
    ("crease", "if w==0 and separating==0:", "if w==0:"),
    ("width", "return width>=600", "return width>600"),
    ("column-cap", "col=rtMin(a: col+1, b: 2)", "col=rtMin(a: col+1, b: 1)"),
    ("rtl", "let rtl=rtFlag", "let rtl=not rtFlag"),
    ("hinge", "if x>ox and end<rtSat", "if false and end<rtSat"),
    ("modal", "if active and modal==0:", "if active:"),
    ("placeholder", "if not modal and route>0 and col<2:", "if false and route>0 and col<2:"),
    ("split", "return dual or width>=minimum", "return width>=minimum"),
]
failures = []
for name,old,new in seeds:
    assert source.count(old)==1, (name,source.count(old))
    (work/"route.lsrk").write_text(source.replace(old,new))
    subprocess.run([os.environ["LASER"],"build",work/"route.lsrk","--target=native64",
                    "--dev","--lean","--emit-abi",work/"abi"],stdout=subprocess.DEVNULL,check=True)
    subprocess.run(["clang","-O0","-ffp-contract=off","-I",work/"abi",
                    work/"abi/route.c","oracle/forced.c","-o",work/"check"],check=True)
    with (S/"replay.bin").open("rb") as data:
        run = subprocess.run([work/"check"],stdin=data,capture_output=True,text=True,timeout=30)
    if run.returncode!=1 or not run.stderr.startswith("mismatch vector "):
        failures.append(name)
        print(name,"SURVIVED or harness failure",run.returncode,run.stderr,flush=True)
    else:
        print(name,run.stderr.strip(),flush=True)
assert not failures, failures
print(len(seeds),"mutations refused")

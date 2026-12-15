"""Each edit must compile with Lean, then fail a value comparison."""
from pathlib import Path
import subprocess
import os

edits = [
    ("margin", "sh_raw(s.margin)", "0.0"),
    ("circle radius", "if circle: ry=sh_raw(s.w)", "if circle: ry=0.0"),
    ("integer rounding", "return q+1", "return q"),
    ("high product", "if lhs!=rhs: return lhs>rhs", "if lhs!=rhs: return false"),
    ("ellipse offset", "else: extent=sh_arc(rx:,ry:,top: d,bottom: d,margin:)", "else: extent=rx"),
    ("arc search", "for step in 0..<64:", "for step in 0..<1:"),
    ("corners", "let first=lo+ay", "let first=lo"),
    ("normalization", "return sh_lesser(a: scale,b: length/total)", "return scale"),
    ("inline origin", "let x=sh_raw(s.ox)", "let x=0.0"),
    ("block origin", "let base=sh_raw(s.oy)", "let base=0.0"),
    ("clip", "if a>=b: return 0", "if a>=b: return 1"),
    ("wrap start", "wrap==1 or wrap==3", "wrap==3"),
    ("wrap end", "wrap==2 or wrap==3", "wrap==3"),
    ("wrap clear", "wrap==1 or wrap==3", "wrap==1"),
    ("strict alpha", "data[pos]<=threshold", "data[pos]<threshold"),
    ("partial row", "available=available+%1", "available=full"),
    ("wide mask", "if high!=0 or as_u32(low)>n: return n", "if high!=0 or as_u32(low)>n: return 0"),
    ("mask edges", "data[pos]>threshold", "data[pos]==threshold"),
    ("edge selection", "if v>y and", "if v>=y and"),
    ("inset edge", "base+(top+r.ay)", "base+(top+1.0)"),
    ("polygon edge", "if n<3: continue", "if n>=0: continue"),
    ("signed saturation", "value>=2147483647.0: return 2147483647", "value>=2147483647.0: return 0"),
    ("outward ceil", "return n+1\n", "return n\n"),
    ("determinant cancellation", "bits=p-%q", "bits=p"),
    ("65th bit", "carry=4294967296.0", "carry=0.0"),
    ("crossing", "let y=e.y+e.dy*t", "let y=e.y"),
    ("partition", "if cross>e.y and", "if cross<e.y and"),
    ("active ordering", "y: mid))<=at", "y: mid))>=at"),
    ("winding", "winding: -1)", "winding: 1)"),
    ("fill rule", "if parity: return", "if not parity: return"),
    ("tie group", "y: mid)!=at: break", "y: mid)==at: break"),
    ("tangent", "let t=margin*(slope/sh_norm(slope))", "let t=0.0"),
    ("sort", "if item>=work[base+child]", "if item<=work[base+child]"),
    ("union", "if b>cursor: cursor=b", "if b>0: cursor=b"),
    ("last gap", "if cursor<width:", "if cursor>width:"),
    ("row framing", "if at>rows.len or rows.len-at<SH_ROW: return false", "if at>=0: return false"),
    ("flow validation", "s.flow>SH_CLEAR", "s.flow>4"),
    ("point validation", "n>(coords-off)/2", "n>coords-off"),
    ("byte validation", "n>bytes-off", "n>bytes+off+1"),
    ("refusal", "return 4294967296|as_u64(n+%1)", "return 4294967296|as_u64(n)"),
    ("limit", "if n==0xffffffff: return SH_LIMIT", "if n==0xffffffff: return 0"),
]
d = Path(os.environ["LANE_ROOT"]) / "scratch"
original = (d / "shapes.lsrk").read_text()
failed = []
for name, old, new in edits:
    assert old in original, name
    path = d / "mutant.lsrk"
    path.write_text(original.replace(old, new))
    wasm = path.with_suffix(".wasm")
    build = subprocess.run([os.environ["LASER"], "build", path, "--target=wasm32",
                            "--release", "--lean", "-o", wasm], capture_output=True, text=True)
    if build.returncode:
        print(name, "build failed", build.stderr[:300], build.stdout[:200])
        failed.append(name)
        continue
    test = subprocess.run(["node", "oracle/replay.mjs", wasm, d / "cases.jsonl"],
                          capture_output=True, text=True, timeout=15)
    if test.returncode and "AssertionError" in test.stderr:
        print("rejected", name, flush=True)
    else:
        failed.append(name)
        print(name, "unexpected", test.returncode, test.stderr[:200])
print(len(edits) - len(failed), "of", len(edits), "rejected", failed)
if failed:
    raise SystemExit(1)

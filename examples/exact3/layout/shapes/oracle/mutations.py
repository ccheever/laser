"""Each edit must compile with Lean, then fail a value comparison."""
from pathlib import Path
import subprocess
import os

edits = [
    ("NEW-M4 active edge upper bound", "e.y+e.dy<=mid", "e.y+e.dy<mid"),
    ("NEW-M2 crossing upper endpoint", "y>=f.y+f.dy", "y>f.y+f.dy"),
    ("B1 touching clip", "if a>=b: return 0", "if a>b: return 0"),
    ("B2 inset band", "top>=hi+margin or bottom<=y-margin", "top>hi+margin or bottom<y-margin"),
    ("S1 inset sides", "left: left-a,right: left+w+b", "left: left-b,right: left+w+a"),
    ("F1 polygon parity", "return s.w==0 or s.w==1", "return true"),
    ("F2 band frame", "if shapes.len%SH_ROW!=0: return SH_BAD\n", "if false: return SH_BAD\n"),
    ("F3 low threshold", "s.w>=0 and s.w<=255", "s.w<=255"),
    ("F3 high threshold", "s.w>=0 and s.w<=255", "s.w>=0"),
    ("edge frame", "if shapes.len%SH_ROW!=0: return SH_BAD_EDGE", "if false: return SH_BAD_EDGE"),
    ("unknown kind", "return s.kind>=SH_INSET and s.kind<=SH_ELLIPSE", "return true"),
    ("negative flow", "s.flow<SH_BOTH or ", ""),
    ("point offset", "off>coords or ", ""),
    ("mask offset", "off>bytes or ", ""),
    ("L1 tangent candidates", "for i in 0..<5:", "for i in 0..<4:"),
    ("L2 chord fallback", "for step in 0..<32:", "for step in 0..<1:"),
    ("C2 low saturation", "value<=-2147483648.0: return SH_MIN_EDGE", "value<=-2147483648.0: return 0"),
    ("W1 determinant overflow", "bits=p+%q", "bits=p+q"),
    ("E1 ellipse lattice", "if circle or margin==0.0:", "if circle:"),
    ("K1 mask row", "i32_to_f64(y)-base-margin", "i32_to_f64(y)-base+margin"),
    ("P1 vertex collision", "if start==used: return sh_short(work.len)\n\t\t\t\tstart=start-1\n\t\t\t\twork[start]=sh_key(y)", "start=start-1\n\t\t\t\twork[start]=sh_key(y)"),
    ("P1 crossing collision", "if start==used: return sh_short(work.len)\n\t\t\t\tstart=start-1\n\t\t\t\twork[start]=sh_key(cross)", "start=start-1\n\t\t\t\twork[start]=sh_key(cross)"),
    ("T1 tie order", "y: mid))<=at", "y: mid))<at"),
    ("A1 arc tie", "return a<b\n", "return a<=b\n"),
    ("G1 mask stop", "return best!=SH_MIN_EDGE and lower>=i32_to_f64(best)", "return false"),
    ("R1 span collision", "if count>=start:", "if count>start:"),
    ("N1 polygon reservation", "as_u64(used)+as_u64(n)+2", "as_u64(used)+as_u64(n)"),
    ("polygon limit", "if need>SH_MAX_WORD: return SH_LIMIT", "if need>SH_MAX_WORD: return 0"),
    ("NE midpoint order", "return lo+(hi-lo)/2.0", "return (lo+hi)/2.0"),
    ("ND tangent direction", "top+sh_lesser(a: t,b: 0.0)", "top+sh_greater(a: t,b: 0.0)"),
    ("NA ellipse edge", "var r=s.h", "var r=s.w"),
    ("NB past row", "as_u32(sh_edge_up(value: y/i32_to_f64(LU_SCALE)))", "as_u32(f64_to_js_i32(y/i32_to_f64(LU_SCALE)))"),
    ("NC negative margin", "let margin=sh_greater(a: 0.0,b: sh_raw(s.margin))\n\t\tlet off", "let margin=sh_raw(s.margin)\n\t\tlet off"),
    ("D1r naive norm", "f64_from_bits(base_hypot(x: f64_to_bits(slope),y: 0x3ff0000000000000))", "f64_sqrt(slope*slope+1.0)"),
    ("hypot omitted residual", "((ly+lx)+hy)+hx", "hy+hx"),
    ("margin", "sh_raw(s.margin)", "0.0"),
    ("circle radius", "if circle: ry=sh_raw(s.w)", "if circle: ry=0.0"),
    ("integer rounding", "return q+1", "return q"),
    ("high product", "if lhs!=rhs: return lhs>rhs", "if lhs!=rhs: return false"),
    ("ellipse offset", "else: extent=sh_arc(rx:,ry:,top: d,bottom: d,margin:)", "else: extent=rx"),
    ("arc search", "let steps=sh_arc_steps(margin)", "let steps=1"),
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
    ("tangent", "let t=margin*(slope/norm)", "let t=0.0"),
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
d = Path(os.environ["TMPDIR"])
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
                          capture_output=True, text=True, timeout=60)
    if test.returncode and "AssertionError" in test.stderr:
        print("rejected", name, flush=True)
    else:
        failed.append(name)
        print(name, "unexpected", test.returncode, test.stderr[:200])
print(len(edits) - len(failed), "of", len(edits), "rejected", failed)
if failed:
    raise SystemExit(1)

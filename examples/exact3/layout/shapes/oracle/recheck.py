"""Reapply the non-equivalent survivors after extracting the tested predicates.

Labels refer to the line in the original sweep. The row-width helper is now
shared. Test both readings of the cross comparison since kmutate reports
the line and operator without a column.
"""
import os
from pathlib import Path
import subprocess
import tempfile

edits = [
    ("polygon:52", "y<=f.y or", "y<f.y or"),
    ("polygon:74", "if i==4: y=bottom", "if true: y=bottom"),
    ("polygon:109", "e.dy==0.0 or e.y>=upper", "e.dy==0.0 and e.y>=upper"),
    ("polygon:113", "y>lower and y<upper:", "y>lower and y<=upper:"),
    ("polygon:121a", "cross<e.y+e.dy", "cross<=e.y+e.dy"),
    ("polygon:121b", "cross<upper:", "cross<=upper:"),
    ("polygon:136", "e.y>mid or", "e.y>=mid or"),
    ("polygon:192", "if need>SH_MAX_WORD:", "if need>=SH_MAX_WORD:"),
    ("polygon:202", "if hi==lo:", "if false:"),
    ("geometry:12", "b!=b or a<b:", "b!=b or a<=b:"),
    ("geometry:120", "if margin==0.0: return 0", "if false: return 0"),
    ("geometry:128", "left>=right or left==low", "left>=right and left==low"),
    ("geometry:139", "if d!=0.0:", "if true:"),
    ("geometry:161", "a.cx<=0.0 or", "a.cx<0.0 or"),
    ("geometry:183", "v>=0.0: extent=sh_greater(a: extent,b: v-ax)", "v>0.0: extent=sh_greater(a: extent,b: v-ax)"),
    ("geometry:186", "v>=0.0: extent=sh_greater(a: extent,b: v-bx)", "v>0.0: extent=sh_greater(a: extent,b: v-bx)"),
    ("edge:56/mask:18", "if remaining>stride: return stride", "if true: return stride"),
    ("lib:23", "if span==0: return as_u64(used)", "if false: return as_u64(used)"),
    ("lib:32a", "if width<=0 or", "if width<0 or"),
    ("lib:32b", "or bottom<=top:", "or bottom<top:"),
    ("lib:41a", "return result>SH_MAX_WORD", "return false"),
    ("lib:41b", "return result>SH_MAX_WORD", "return result>=SH_MAX_WORD"),
    ("mask:10", "bytes%stride!=0:", "true:"),
    ("mask:11", "if available<end:", "if false:"),
    ("mask:32a", "if data[pos]<=threshold: break", "if true: break"),
    ("mask:32b", "if data[pos]<=threshold: break", "if data[pos]<threshold: break"),
    ("mask:36", "if span!=0:\n\t\t\t\tif count>=spans.len", "if true:\n\t\t\t\tif count>=spans.len"),
    ("model:122a", "high!=0 or as_u32(low)>n", "high!=0 and as_u32(low)>n"),
    ("model:122b", "high!=0 or as_u32(low)>n", "false"),
    ("roots:20", "if ex==2047 or b==0:", "if false:"),
]

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
    d = Path(tmp)
    cases = d / "cases.jsonl"
    cases.write_bytes(b"".join(Path(f"oracle/{n}.jsonl").read_bytes()
                               for n in ("fixtures", "polygons", "horizontal", "boundaries")))
    path = d / "shapes.lsrk"
    source = (Path(os.environ["TMPDIR"]) / "shapes.lsrk").read_text()
    wasm = d / "shapes.wasm"
    failed = []
    for label, old, new in [("baseline", "", "")] + edits:
        if old and source.count(old) != 1:
            print(label, "expected one site", source.count(old), flush=True)
            failed.append(label)
            continue
        path.write_text(source.replace(old, new))
        subprocess.run([os.environ["LASER"], "build", path, "--release", "--lean",
                        "--target=wasm32", "-o", wasm], stdout=subprocess.DEVNULL, check=True)
        run = subprocess.run(["node", "oracle/replay.mjs", wasm, cases],
                             text=True, capture_output=True, timeout=60)
        if label == "baseline":
            assert run.returncode == 0, run.stderr
        elif run.returncode and "AssertionError" in run.stderr:
            print(label, "refused", flush=True)
        else:
            print(label, "unexpected", run.returncode, run.stderr[:140], flush=True)
            failed.append(label)
    assert not failed, failed

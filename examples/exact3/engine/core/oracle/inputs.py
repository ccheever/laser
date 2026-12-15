"""Harvest test inputs and the full counter schema from the untouched tree."""
from pathlib import Path
import os, re

src = Path(os.environ["CORE_RUST"])
tests = (src / "tests/window2d.rs").read_text().split("#[test]")
assert len(tests) == 3

def args(pattern, text):
    return [list(map(int, re.findall(r"\d+", s.replace("_", ""))))
            for s in re.findall(pattern, re.sub(r"//[^\n]*", "", text))]

def news(text):
    return args(r"Window2D::new\(([^)]+)\)", text)

def steps(text):
    return args(r"\.scroll_step\(([^)]+)\)", text)

(initial,), (bad, small) = map(news, tests[1:])
q = args(r"\.cell_id\(CellCoord \{([^}]+)\}", tests[1])
assert len(q) == 5 and q[0] == q[2] == q[4] and q[1] == q[3]
# Each delta also carries all live coordinates. Probe the two explicit keys.
valid = initial + sum((a+b for a,b in zip(steps(tests[1]), [q[1],q[0],q[3],q[4]], strict=True)), [])
denied = steps(tests[2])
assert len(denied) == 3
invalid = small + sum((a+[0,0] for a in denied), [])
bounds = [bad + [0]*4] + [small + a for a in denied]
fields = re.findall(r"pub (\w+): u64,", (src / "src/table_work.rs").read_text())
assert len(fields) == 21
with open("fixtures.rs", "w") as f:
    print(f"const VALID:&[u32]=&{valid}; const INVALID:&[u32]=&{invalid};", file=f)
    print(f"const DENIED:[[u32;8];4]={bounds};", file=f)
    print("fn snapshot(t:exact_core::table_work::TableCounters)->[u64;21]{[", file=f)
    print(",".join("t."+name for name in fields), "]}", file=f)
    print("fn edit(t:&mut exact_core::table_work::TableCounters,i:usize,x:u64){match i{", file=f)
    for i, name in enumerate(fields):
        print(f"{i}=>t.{name}=x,", file=f)
    print("_=>unreachable!()}}", file=f)

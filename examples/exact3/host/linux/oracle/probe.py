"""Replay all vectors and private checks for one file in a kmutate copy."""
from check import Path, d, laser, replay, run, sources
from tempfile import TemporaryDirectory
import json
import re
import sys

groups={
    'keymap':('key','keymap_bounds'),
    'keys':('bit held chord name','key_bounds'),
    'remote':('remote','remote_bounds'),
}
def probe(name):
    kinds, extra=groups[name]
    rows=[line for line in Path("oracle/vectors.txt").read_text().splitlines()
          if line.split()[0] in kinds.split()]
    assert rows
    full=sources()+"\n"+replay("\n".join(rows))
    # Resolve the dependency closure from the actual joined source. Mutations
    # change a callee or body in the copy, never a precompiled test object.
    decls={m[1]:m[0] for m in re.finditer(
        r"^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+).*\n(?:  .*\n)*",full,re.M)}
    roots=["test_lx_"+str(i) for i in range(len(rows))]+["test_lx_"+n for n in extra.split()]
    need=set()
    while roots:
        key=roots.pop()
        if key in need: continue
        need.add(key)
        roots.extend(set(re.findall(r"\b\w+\b",decls[key])).intersection(decls)-need)
    assert any(x in need for x in re.findall(r"^(?:pub )?fn (\w+)",Path(name+".lsrk").read_text(),re.M))
    with TemporaryDirectory(dir=d) as td:
        src=Path(td)/"probe.lsrk"
        src.write_text("\n".join(body for k,body in decls.items() if k in need))
        result=json.loads(run(laser,"test",src,"--json"))
        assert result["ok"] and result["passed"]==len(rows)+len(extra.split()),result
        print(result)
if __name__=="__main__":
    probe(sys.argv[1])

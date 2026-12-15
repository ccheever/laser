from collections import defaultdict
from pathlib import Path
import re
import struct

def tests(data, cases):
    source = Path("oracle/replay.lsrk").read_text()+Path("oracle/cases.lsrk").read_text()
    for i,row in enumerate(data.splitlines()):
        fields="seed want_id spent live present empty".split()
        assert len(row.split()) == len(fields), row
        args = ", ".join(f"{n}: {v}" for n,v in zip(fields,row.split()))
        source+=f"\npub fn test_la_graph_{i}() -> bool:\n\tfacets fuel\n\treturn la_graph_trace({args})\n"
    groups=defaultdict(list)
    for line in cases.splitlines():
        name,*values=line.split()
        groups[name].append(list(map(int,values)))
    counts={key:len(rows) for key,rows in groups.items()}
    groups["cache"]+=groups.pop("drop")
    for tag,rows in groups.items():
        step={"sizes":13,"overflow":25,"normalize":16}.get(tag,len(rows))
        for i in range(0,len(rows),step):
            batch=rows[i:i+step]
            buf=b"".join(struct.pack("<Q",v) for row in batch for v in row)
            literal='b"'+''.join(f'\\x{x:02x}' for x in buf)+'"'
            code={"memo":1,"overflow":2,"normalize":3}.get(tag)
            expr=(f"values(bytes: {literal}, tag: {code}, width: {len(batch[0])})"
                  if code else f"{tag}({literal})")
            source+=f"\npub fn test_la_graph_{tag}_{i}() -> bool:\n\tfacets fuel\n\treturn la_graph_test_{expr}\n"
    extra=Path("oracle/extra.txt").read_text().splitlines()
    buf=b"".join(struct.pack("<I",int(v)) for row in extra for v in row.split()[1:])
    assert len(buf)==240
    literal='b"'+''.join(f'\\x{x:02x}' for x in buf)+'"'
    source+=Path("oracle/extra.lsrk").read_text()
    source+=f"\npub fn test_la_graph_child() -> bool:\n\tfacets fuel\n\treturn la_graph_test_child({literal})\n"
    counts["child_list_column"]=len(extra)
    tree=Path("oracle/reuse.txt").read_text().splitlines()
    buf=b"".join(struct.pack("<Q",int(v)) for row in tree for v in row.split())
    assert len(buf)==144
    literal='b"'+''.join(f'\\x{x:02x}' for x in buf)+'"'
    counts["tree"]=len(tree)
    source+=Path("oracle/reuse.lsrk").read_text()
    for case in ("epoch","reparent"):
        source+=f"""
pub fn test_la_graph_tree_{case}() -> bool:
	facets fuel
	var m: FixedArray[u64, 256]=fixed_new()
	var h: FixedArray[u64, 2048]=fixed_new()
	var crossed: FixedArray[u64, 16]=fixed_new()
	return la_graph_{case}_case(edit m: m.as_mut_slice(), edit h: h.as_mut_slice(), edit crossed: crossed.as_mut_slice(), expect: {literal})
"""
    for path in sorted(Path("tests").glob("*.lsrk")):
        source+="\n"+path.read_text()
    names=re.findall(r"^pub fn (test_la_\w+)\(",source,re.M)
    source+="\n@export_abi\npub fn la_graph_replay(index: u32) -> bool:\n\tfacets fuel\n"
    source+="".join(f"\tif index=={i}: return {name}()\n" for i,name in enumerate(names))
    return source+"\treturn false\n",names,counts

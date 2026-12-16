"""Generate compact K tests from Rust fixture answers."""
import json,struct
from pathlib import Path
from cases import b
def additional(name):
    source=Path("oracle/"+name+"_tests.lsrk").read_text()
    if name in ("launch_rows","lines"):
        for i,line in enumerate(Path("oracle/launch-fixed.jsonl").read_text().splitlines()):
            wire,load,words,expected=json.loads(line)
            data=b(struct.pack("<39Q",*load,*words))
            source+=f"""
@export_abi
pub fn test_{name}_reading_{i}() -> bool:
	facets fuel
	let data={data}
	var d: FixedArray[u64,36]=fixed_new()
"""
            if name=="launch_rows":
                source+=f"""	let wire={b(bytes(wire))}
	if at_measure_series(wire:,report: true,edit dst: d.as_mut_slice().take_mut(35))!=7: return false
	if at_measure_series(wire:,report: true,edit dst: d.as_mut_slice())!=0: return false
	for i in 0..<36:
		if d[i]!=data.read_u64_le(8*i+24): return false
	return true
"""
            else:
                source+=f"""	var load: FixedArray[u64,3]=fixed_new()
	for i in 0..<3: load[i]=data.read_u64_le(8*i)
	for i in 0..<36: d[i]=data.read_u64_le(8*i+24)
	var dst: FixedArray[u8,{len(expected)}]=fixed_new()
	let n=at_measure_lines_of(load: load.as_slice(),report: d.as_slice(),edit dst: dst.as_mut_slice())
	return n=={len(expected)} and dst.as_slice().eq_at(0,{b(expected)})
"""
    return source
def additions():
    return [p[:-5] for p in Path("order").read_text().splitlines() if not p.startswith("vendor/") and Path("oracle/"+p[:-5]+"_tests.lsrk").exists()]

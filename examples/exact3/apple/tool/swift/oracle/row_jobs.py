from pathlib import Path
import json
from replay import flags,literal

def tests():
    out=[]
    for i,key in enumerate(['EXACT_APPLE_WORKER','EXACT_APPLE_ROW_RASTER','app.json','app.ibc','CARGO_TARGET_DIR']):
        out.append(f'''@export_abi
pub fn test_at_host_key_{i}() -> bool:
	facets fuel
	var d: FixedArray[u8,32]=fixed_new()
	for cap in 0..<{len(key)}:
		if at_swift_host_key(which: {i}, edit dst: d.as_mut_slice().take_mut(cap))!= -{len(key)}: return false
	return at_swift_host_key(which: {i}, edit dst: d.as_mut_slice())=={len(key)} and d.as_slice().eq_at(0,b"{key}")
''')
    out.append('''@export_abi
pub fn test_at_host_bad_key() -> bool:
	facets fuel
	var d: FixedArray[u8,32]=fixed_new()
	return at_swift_host_key(which: 5, edit dst: d.as_mut_slice())== -4294967296 and at_swift_host_key(which: 0xffffffff, edit dst: d.as_mut_slice())== -4294967296
''')
    for line in Path('oracle/edges.jsonl').read_text().splitlines():
        tag,*fields=json.loads(line)
        if tag!='bridge':continue
        mask,data=fields
        want=[(mask&4)+(mask>>3)]+data
        call='at_swift_row_job(root: b"work/", '+flags('gestures pan carrier',mask)+', reports: true, development: false, simulator: false, '
        size=len(want)
        out.append(f'''@export_abi
pub fn test_at_bridge_job_{mask}() -> bool:
	facets fuel
	var d: FixedArray[u8,{size}]=fixed_new()
	if {call}stage: 0, present: false, data: b"", edit dst: d.as_mut_slice().take_mut(0))!= -1: return false
	if {call}stage: 0, present: false, data: b"", edit dst: d.as_mut_slice())!=1 or d[0]!=2: return false
	if {call}stage: 1, present: false, data: b"", edit dst: d.as_mut_slice())!=1 or d[0]!=3: return false
	if {call}stage: 3, present: true, data: b"", edit dst: d.as_mut_slice())!= -4294967296: return false
	let value=b"{mask>>3}"
	if {call}stage: 1, present: true, data: value, edit dst: d.as_mut_slice().take_mut({size-1}))!= -{size}: return false
	return {call}stage: 1, present: true, data: value, edit dst: d.as_mut_slice())=={size} and d.as_slice().eq_at(0,{literal(want)})
''')
    return '\n'.join(out)

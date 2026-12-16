from pathlib import Path
from run import join,run,laser,tmp
from sizing_check import sources
def source():
    return join(sources+["vendor/layout/api/lengths/positioned.lsrk","vendor/layout/api/lists/store.lsrk","vendor/layout/api/lists/space.lsrk","shared/alignment.lsrk","flow/align.lsrk","geometry/oracle/values.lsrk"]+
        ["position/"+f for f in Path("position/SOURCES").read_text().splitlines()])
if __name__=="__main__":
    p=tmp/"position.lsrk"
    p.write_text(source())
    print(run(laser,"build",p,"--lean","--release","--static-lib",tmp/"libposition.a","--json")[:80])

def contract():
    return """
@export_abi
pub fn lb_position_contract() -> bool:
	facets no_gc, fuel
	var row: FixedArray[u8,712]=fixed_new()
	var reply: FixedArray[u32,32]=fixed_new()
	var tiny: FixedArray[u32,31]=fixed_new()
	if lb_position_call(row: row.as_slice().take(3),edit dst: reply.as_mut_slice()): return false
	if lb_position_call(row: row.as_slice(),edit dst: tiny.as_mut_slice()): return false
	for op in 0..<10:
		row[0]=as_u8(op)
		var n: u32=712
		if op==4: n=284
		if op==5 or op==6: n=260
		if op==7: n=148
		if op==8: n=72
		if lb_position_call(row: row.as_slice().take(n-1),edit dst: reply.as_mut_slice()): return false
		let accepted=lb_position_call(row: row.as_slice().take(n),edit dst: reply.as_mut_slice())
		if accepted!=(op<9): return false
	return true

pub fn test_lb_position_contract() -> bool:
	facets no_gc, fuel
	return lb_position_contract()
"""

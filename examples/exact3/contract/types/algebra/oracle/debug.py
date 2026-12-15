def table(data,lit):
    edges=[int(x) for x in data.split()]
    raw=b"".join(n.to_bytes(4,"little") for n in edges)
    return """// Generated from every scalar by oracle/debug.rs in the pinned toolchain.
fn ct_ag_escaped(x: u32) -> bool:
	let changes="""+lit(raw)+"""
	var lo: u32=0
	var hi=changes.len/4
	while lo<hi:
		let mid=lo+(hi-lo)/2
		if changes.read_u32_le(mid*4)<=x: lo=mid+1
		else: hi=mid
	return lo%2==1
"""

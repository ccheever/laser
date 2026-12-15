"""One Pilot restart per independently constructed Rust map and set."""
import struct


def tests(blob):
    generated=[]
    offset=total=0
    while offset<len(blob):
        n=struct.unpack_from("<I",blob,offset)[0]
        offset+=4
        raw=blob[offset:offset+32*n]
        offset+=32*n
        literal="".join(f"\\x{b:02x}" for b in raw)
        size=max(max(row[6:8]) for row in struct.iter_unpack("<8I",raw))
        cap=1<<max(2,(size-1).bit_length())
        if cap<=64:
            body="let first=la_map_replay(data:, is_set: 0)\n\tif first!=0: return first\n\treturn la_map_replay(data:, is_set: 1)"
        else:
            body=f'''var meta: FixedArray[u64, {3*(cap+1)}]=fixed_new()
	var buckets: FixedArray[u64, {4*cap}]=fixed_new()
	var keys: FixedArray[u32, {cap+1}]=fixed_new()
	var values: FixedArray[u32, {cap+1}]=fixed_new()
	let first=la_map_stream(edit meta: meta.as_mut_slice(), edit buckets: buckets.as_mut_slice(), edit keys: keys.as_mut_slice(), edit values: values.as_mut_slice(), data:, is_set: 0)
	if first!=0: return first
	return la_map_stream(edit meta: meta.as_mut_slice(), edit buckets: buckets.as_mut_slice(), edit keys: keys.as_mut_slice(), edit values: values.as_mut_slice(), data:, is_set: 1)'''
        generated.append(f'fn test_la_buckets_{len(generated)}() -> u32:\n\tfacets no_gc, fuel\n\tlet data=b"{literal}"\n\t{body}\n')
        total+=n
    assert offset==len(blob)
    return "\n".join(generated),total

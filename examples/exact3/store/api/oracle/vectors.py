"""Verify the frozen Rust input/output pair and embed it as K ROM."""
import gzip
from pathlib import Path
import sys

id, directory = sys.argv[1:]
def data(ext):
    raw = Path(id+'.'+ext).read_bytes()
    saved = Path(directory)/'oracle'/('vectors.'+ext+'.gz')
    if gzip.decompress(saved.read_bytes()) != raw:
        raise ValueError('Pinned Rust vector changed: '+str(saved))
    return 'b"'+''.join('\\x%02x'%b for b in raw)+'"'

n = Path(id+'.out').stat().st_size
print(f"""
pub fn test_{id}_rust_vectors() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {n+256}]=fixed_new()
	var work: FixedArray[u8, 8192]=fixed_new()
	let input={data('in')}
	let expected={data('out')}
	let count={id}_replay(input:, edit dst: dst.as_mut_slice(), edit work: work.as_mut_slice())
	if count!=expected.len: return false
	for i in 0..<expected.len:
		if dst.at(i)!=expected[i]: return false
	return true""")

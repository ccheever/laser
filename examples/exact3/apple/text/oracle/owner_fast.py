"""Small owner sequences for the Wasm pass before building the Rust driver."""
from build import *

def tests(name):
    if name=='bucket':return (root/'oracle/bucket_private.lsrk').read_text()
    body={
        'flow':'''var f: AppleTextFlow=AppleTextFlow()
	var dst: FixedArray[u32, 3]=fixed_new()
	var wire: FixedArray[u8, 28]=fixed_new()
	if not f.flow_begin(n: 1, emit: 0, scroll_bits: 0, view_bits: 0): return false
	if f.flow_step(block: 0, height: 0, lines: 0, edit dst: dst.as_mut_slice())!=1: return false
	if f.flow_step(block: 0, height: 64, lines: 2, edit dst: dst.as_mut_slice())!=4: return false
	if dst[0]!=0 or dst[1]!=0 or dst[2]!=0x3f800000: return false
	if f.flow_step(block: 0, height: 0, lines: 0, edit dst: dst.as_mut_slice())!=5: return false
	if not f.flow_end(nanos: 0, edit dst: wire.as_mut_slice()): return false
	return wire.as_slice().read_u32_le(16)==2 and wire.as_slice().read_u32_le(24)==1''',
        'fonts':'''var f: AppleTextFonts=AppleTextFonts()
	if f.font_get(face: 2, size: 0)!=0: return false
	if not f.font_add(face: 2, size: 0, handle: 7): return false
	if not f.font_add(face: 1, size: 0, handle: 8): return false
	if f.font_add(face: 2, size: 0, handle: 9): return false
	if f.font_get(face: 2, size: 0)!=7: return false
	return f.font_pop()==7 and f.font_pop()==8 and f.font_pop()==0''',
        'callback':'''var a: AppleStyled=AppleStyled()
	var s: FixedArray[u32, 26]=fixed_new()
	var rows: FixedArray[u32, 28]=fixed_new()
	var bytes: FixedArray[u8, 12]=fixed_new()
	var metrics: FixedArray[u32, 3]=fixed_new()
	var loan: FixedArray[u32, 29]=fixed_new()
	if not a.append(text: b"", row: s.as_slice(), strut: true): return false
	if a.size()!=12: return false
	if a.publish(kind: 1, bits: 0, canvas: false, edit rows: rows.as_mut_slice(), edit bytes: bytes.as_mut_slice(), edit metrics: metrics.as_mut_slice(), edit loan: loan.as_mut_slice())!=1: return false
	if loan[0]!=0x80000000 or not a.finish(status: 0): return false
	return not a.finish(status: 0)'''}[name]
    return '\n@export_abi\npub fn test_apple_owner() -> bool:\n\tfacets fuel\n\t'+body+'\n'

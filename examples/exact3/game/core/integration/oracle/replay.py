from pathlib import Path


def literal(raw):
    return 'b"' + ''.join('\\x%02x' % b for b in raw) + '"'


def cases(folder):
    lines = (folder/'numbers.tsv').read_text().splitlines()
    yield (folder/'replay.lsrk').read_text()
    for start in range(0, len(lines), 32):
        yield f'pub fn test_gc_integration_{start}() -> bool:'
        for line in lines[start:start+32]:
            player, word, shape, inline, blob, n, pos, at = line.split()
            yield (f'\tif not gc_integration_number(player: {player}, word: {word}, shape: {shape}, '
                   f'inline_value: {inline}, expected: {literal(bytes.fromhex(blob))}, '
                   f'n: {n}, pos: {pos}, at: {at}): return false')
        yield '\treturn true'
    wgsl = (folder/'track.wgsl').read_bytes()
    yield f'''
pub fn test_gc_integration_track() -> bool:
	var buf: FixedArray[u8, {len(wgsl)}]=fixed_new()
	let expected={literal(wgsl)}
	if gc_integration_shader(edit dst: buf.as_mut_slice().take_mut({len(wgsl)-1}))!=GD_NONE: return false
	if buf[0]!=0: return false
	if gc_integration_shader(edit dst: buf.as_mut_slice())!=expected.len: return false
	return buf.as_slice().eq_at(0, expected)
'''

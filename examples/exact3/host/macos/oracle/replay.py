from pathlib import Path


def literal(data):
    return 'b"' + ''.join(f'\\x{b:02x}' for b in data) + '"'


def tests():
    yield '''
fn mac_name_case(s, expected: Slice[u8]) -> bool:
	facets fuel
	var buf: FixedArray[u8, 256]=fixed_new()
	let n=mac_executable(name: s, edit dst: buf.as_mut_slice().take_mut(expected.len))
	if n!=as_i64(expected.len): return false
	if not buf.as_slice().eq_at(0,expected): return false
	let short=mac_executable(name: s, edit dst: buf.as_mut_slice().take_mut(expected.len-1))
	return short==n

pub fn test_mac_invalid_utf8() -> bool:
	facets fuel
	var buf: FixedArray[u8, 8]=fixed_new()
	return mac_executable(name: b"\\xff", edit dst: buf.as_mut_slice()) == -1
'''
    for i, line in enumerate(Path('oracle/names.tsv').read_text().splitlines()):
        s, expected = (bytes.fromhex(v) for v in line.split('\t'))
        yield f'''pub fn test_mac_name_{i}() -> bool:
	facets fuel
	return mac_name_case(s: {literal(s)}, expected: {literal(expected)})
'''
    for i, line in enumerate(Path('oracle/emit.tsv').read_text().splitlines()):
        name, mask, data, header, swift = line.split('\t')
        flags = int(mask)
        names = literal(bytes.fromhex(data))
        fields = {
            'updates': ['delivery', 'ibex'],
            'native_views': ['worker', 'views', 'modules'],
            'reader': ['worker', 'webview'],
            'calls': ['worker', 'store', 'ibex', 'workspace', 'modules'],
            'launch': []
        }
        params = {v: str(bool(flags & (1 << j))).lower() for j, v in enumerate(fields[name])}
        if name == 'launch':
            yield f'''pub fn test_mac_valid_{i}() -> bool:
	facets fuel
	return mac_launch_valid({names})=={str(bool(flags)).lower()}
'''
            if not flags:
                continue
            params['names'] = names
        if name == 'calls':
            params['sources'] = names
        if name == 'native_views':
            params = {k: params[k] for k in ['modules', 'worker', 'views']}
        if name == 'reader':
            params = {k: params[k] for k in ['webview', 'worker']}
        for part, output in [('swift',swift), ('header',header)]:
            if name in ['updates','launch']:
                if part == 'header':
                    continue
                args = params
            else:
                args = dict(header=str(part == 'header').lower(), **params)
            value = bytes.fromhex(output)
            call = f'mac_{name}(' + ''.join(f'{k}: {v}, ' for k,v in args.items())
            yield f'''pub fn test_mac_{name}_{part}_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8, {max(1,len(value))}]=fixed_new()
	let need={call}edit dst: buf.as_mut_slice().take_mut(0))
	if need!={len(value)}: return false
	let n={call}edit dst: buf.as_mut_slice())
	return n==need and buf.as_slice().eq_at(0,{literal(value)})
'''

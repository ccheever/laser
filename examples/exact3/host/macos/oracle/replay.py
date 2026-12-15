import gzip
import json
from pathlib import Path


def literal(data):
    return 'b"' + ''.join(f'\\x{b:02x}' for b in data) + '"'


def tests(core=False):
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
        if name=='reader' and params['webview']=='true' and params['worker']=='true':
            value=bytes.fromhex(swift)
            pos=value.rindex(b'rules: "')+8
            yield f"""pub fn test_mac_reader_short_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{pos}]=fixed_new()
	let size=mac_reader(header:false,webview:true,worker:true,edit dst:buf.as_mut_slice())
	return size=={len(value)} and buf.as_slice().eq_at(0,{literal(value[:pos])})
"""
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
    yield '''
pub fn test_mac_valid_truncated() -> bool:
	facets fuel
	if mac_launch_valid(b"\\x01\\x00\\x00"): return false
	if mac_launch_valid(b"\\x02\\x00\\x00\\x00a"): return false
	if mac_launch_valid(b"\\xff\\xff\\xff\\xff"): return false
	if mac_contains(names: b"\\x01",value: b""): return false
	if mac_contains(names: b"\\x01\\x00\\x00\\x00aXXX",value: b"b"): return false
	if mac_contains(names: b"\\x01\\x00\\x00\\x00",value: b""): return false
	if mac_contains(names: b"\\x01\\x00\\x00\\x00",value: b"x"): return false
	if not mac_contains(names: b"\\x00\\x00\\x00\\x00",value: b""): return false
	return true
'''
    yield f"""pub fn test_mac_bytes_overflow() -> bool:
	facets fuel
	return not mac_contains(names:{literal(bytes([255]*4 + [0]*258))}, value:{literal(bytes(255))})
"""
    for row in Path('oracle/emit.tsv').read_text().splitlines():
        name, valid, data, _, value = row.split('\t')
        if name == 'launch' and bytes.fromhex(data).endswith(b'apple'):
            expected = bytes.fromhex(value)
            end = expected.index(b'AppleLaunch.self')
            yield f'''pub fn test_mac_valid_boundary() -> bool:
	facets fuel
	var buf: FixedArray[u8, {end}]=fixed_new()
	let n=mac_launch(names: {literal(bytes.fromhex(data))}, edit dst: buf.as_mut_slice())
	return n=={len(expected)} and buf.as_slice().eq_at(0,{literal(expected[:end])})
'''
    yield '''
pub fn test_mac_bytes_limits() -> bool:
	facets fuel
	var buf: FixedArray[u8,3]=fixed_new()
	if mac_start(n:4294967297, size:3)!=3: return false
	if mac_start(n:2, size:3)!=2: return false
	if mac_append(edit dst:buf.as_mut_slice(), n:1, value:b"XYZ")!=4: return false
	if buf[1]!=0: return false
	if mac_append(edit dst:buf.as_mut_slice(), n:1, value:b"XY")!=3: return false
	return buf.as_slice().eq_at(1,b"XY")
'''
    if not core: yield from link_cases()
    if not core:
        yield from metadata_cases()
        yield from permission_cases()
        from more import extra_cases
        yield from extra_cases()
    if not core:
        from node_cases import node_cases
        yield from node_cases()
        yield Path("oracle/protocol.lsrk").read_text()

def link_cases():
    for index in [0,1]:
        prefix = Path(f'oracle/case{index}')
        flags = literal(prefix.with_suffix('.bits').read_bytes())
        weights = prefix.with_suffix('.weights').read_bytes()
        assign = ''.join(f'\tw[{i//4}]={int.from_bytes(weights[i:i+4],"little")}\n'
                         for i in range(0,len(weights),4))
        for header, extension in [('true','.h'),('false','.swift')]:
            data = (gzip.decompress(prefix.with_suffix('.swift.gz').read_bytes()) if extension=='.swift'
                    else prefix.with_suffix(extension).read_bytes())
            args = f'header:{header}, flags:{flags}, weights:w.as_slice(), names:b"", sources:b"", delivery:false, ibex:{str(index==1).lower()}'
            yield f'''pub fn test_mac_links_{index}_{header}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{len(data)}]=fixed_new()
	var w: FixedArray[u32,{len(weights)//4}]=fixed_new()
{assign}	let n=mac_links({args}, edit dst:buf.as_mut_slice())
	return n=={len(data)} and buf.as_slice().eq_at(0,{literal(data)})
'''


    # The native harvest first checks every byte against stock Rust. Replay
    # length and the complete byte stream's FNV-1a on all targets, including
    # plans that differ by just one selected branch.
    rows=[line.split('\t') for line in Path('oracle/links.tsv').read_text().splitlines()]
    capacity=max(int(row[6]) for row in rows)
    yield f"""fn mac_check_link(header: bool, flags: Slice[u8], weights: Slice[u32], names, sources: Slice[u8], ibex: bool, size, digest: u64) -> bool:
	facets fuel
	var buf: FixedArray[u8,{capacity}]=fixed_new()
	let n=mac_links(header:,flags:,weights:,names:,sources:,delivery:false,ibex:,edit dst:buf.as_mut_slice())
	if n!=size or n>as_u64(buf.as_slice().len): return false
	var hash: u64=0xcbf29ce484222325
	for i in 0..<as_u32(n):
		hash=(hash^as_u64(buf[i]))*%0x100000001b3
	return hash==digest
"""
    for i,(header,bits,weights,names,sources,ibex,size,digest) in enumerate(rows):
        data=bytes.fromhex(weights)
        assign=''.join(f'\tw[{j//4}]={int.from_bytes(data[j:j+4],"little")}\n' for j in range(0,len(data),4))
        yield f"""pub fn test_mac_links_plan_{i//2}_{header}() -> bool:
	facets fuel
	var w: FixedArray[u32,{max(1,len(data)//4)}]=fixed_new()
{assign}	return mac_check_link(header:{header}, flags:{literal(bytes.fromhex(bits))}, weights:w.as_slice().take({len(data)//4}), names:{literal(bytes.fromhex(names))}, sources:{literal(bytes.fromhex(sources))}, ibex:{ibex}, size:{size}, digest:{digest})
"""

def metadata_cases():
    for i, row in enumerate(Path('oracle/config.tsv').read_text().splitlines()):
        kind, expected, *parts=row.split('\t')
        pre=f'pub fn test_mac_{kind}_{i}() -> bool:\n\tfacets fuel\n'
        if kind=='plist':
            fields, schemes, dimensions, xml=parts
            bits=int(expected)
            packet=bytes.fromhex(fields)
            for number in range(8):
                size=int.from_bytes(packet[:4],'little')
                item,packet=packet[4:4+size],packet[4+size:]
            if item:
                w=json.loads(item)
                ids=w['panes']+w['dividers']+[w['rows'],w['documentField'],w['documentTitle']]
                indicator=w['unsavedIndicator'] is not None
                if indicator:ids.append(w['unsavedIndicator'])
                packed=b''.join(len(k.encode()).to_bytes(4,'little')+k.encode() for k in ids)
                opts=f"names:{literal(packed)},panes:{len(w['panes'])},dividers:{len(w['dividers'])},indicator:{str(indicator).lower()}"
                yield f"""pub fn test_mac_plist_json_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{len(packed)*6+128}]=fixed_new()
	let size=mac_workspace_json({opts},edit dst:buf.as_mut_slice())
	return size=={len(item)} and buf.as_slice().eq_at(0,{literal(item)})
"""
            options=', '.join(f'{k}:{str(bool(bits&(1<<b))).lower()}' for b,k in [(0,'accessory'),(2,'otp'),(3,'fonts'),(1,'keep')])
            assign=''.join(f'\td[{j}]={v}\n' for j,v in enumerate(dimensions.split(',')))
            args=f'data:{literal(bytes.fromhex(fields))}, schemes:{literal(bytes.fromhex(schemes))}, dimensions:d.as_slice(), '+options
            data=bytes.fromhex(xml)
            yield pre+f'''	var d: FixedArray[u64,4]=fixed_new()
	var buf: FixedArray[u8,{len(data)}]=fixed_new()
{assign}	let n=mac_plist({args}, edit dst:buf.as_mut_slice())
	return n=={len(data)} and buf.as_slice().eq_at(0,{literal(data)})
'''
        elif kind=='window':
            args=', '.join(f'{k}:{v}' for k,v in zip(['width','height','min_width','min_height'],parts))
            yield pre+f'\treturn mac_window({args})=={expected}\n'
        elif kind=='store':
            yield pre+f'\treturn mac_store(store:{parts[0]}, names:{literal(bytes.fromhex(parts[1]))})=={expected}\n'
        elif kind=='identity':
            yield pre+f'\treturn mac_identity(name:{literal(bytes.fromhex(parts[0]))}, identifier:{literal(bytes.fromhex(parts[1]))})=={expected}\n'


def permission_cases():
    for i,row in enumerate(Path('oracle/permissions.tsv').read_text().splitlines()):
        callbacks,purposes,tag,values,fragment,usage,ent=row.split('\t')
        def field(data):
            return literal(bytes.fromhex(data))
        args = f'callbacks:{field(callbacks)}, purposes:{field(purposes)}, roles:{literal(bytes([int(tag)]))}, values:{field(values)}'
        for name,call,data in [('permissions',args,fragment),('entitlements',f'usage:{field(usage)}',ent)]:
            size=len(bytes.fromhex(data))
            yield f'''pub fn test_mac_plist_{name}_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{size}]=fixed_new()
	let n=mac_{name}({call}, edit dst:buf.as_mut_slice())
	return n=={size} and buf.as_slice().eq_at(0,{field(data)})
'''

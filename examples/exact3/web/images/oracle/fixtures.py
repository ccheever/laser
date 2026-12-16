from pathlib import Path
from struct import pack

def fixtures(literal):
    data=bytearray()
    for line in Path('oracle/fixtures.tsv').read_text().splitlines():
        op,flags,*fields=line.split('\t')
        if op=='13' and fields[-1]=='-': fields[-1]=''
        args=list(map(bytes.fromhex,fields))
        data+=pack('<6I',int(op),int(flags),*map(len,args))+b''.join(args)
    return Path('oracle/replay.lsrk').read_text()+'\npub fn test_web_images_fixtures() -> u32:\n\treturn web_images_replay('+literal(data)+')\n'

def flows(literal):
    code=''
    for i,line in enumerate(Path('oracle/flow.tsv').read_text().splitlines()):
        *fields,length=line.split('\t')
        rows,text,answer=map(bytes.fromhex,fields)
        assert len(answer)==int(length)
        code+=f'''
pub fn test_web_images_flow_{i}() -> u32:
	var dst: FixedArray[u8,4096]=fixed_new()
	let n=web_assets_walk(rows: {literal(rows)}, text: {literal(text)}, direct: false, edit dst: dst.as_mut_slice())
	if n!={len(answer)}: return as_u32(n)+%2
	let expected={literal(answer)}
	for i in 0..<expected.len:
		if expected[i]!=dst[i]: return i+10000
	return 0
'''
    depth=bytes(int(v) for row in Path('oracle/depths.tsv').read_text().splitlines() for v in row.split())
    code+=f"""
pub fn test_web_images_field_limits() -> u32:
	var atoms: Arena[WebImagesAtom]=arena_new(0)
	if web_images_add(edit atoms:, a: web_images_atom(kind: 0, id: 0, size: 0))!=0: return 1
	let steps={literal(depth)}
	var path: u32=0
	for i in 0..<steps.len/3:
		let field=as_u32(steps[i*3])
		path=web_images_path(edit atoms:, parent: path, field:)
		let node=atoms.at(path)
		if node.size!=as_u32(steps[i*3+1]) or node.id!=as_u32(steps[i*3+2]): return i+2
	return 0
"""
    return code

def cache(literal):
    data=bytearray()
    for line in Path('oracle/cache.tsv').read_text().splitlines():
        bits,raw,reads,size,count,digest,path,retain,w,h,name,framed=line.split('\t')
        args=[bytes.fromhex(raw),bytes.fromhex(name),digest.encode(),path.encode(),framed.encode()]
        data+=pack('<11I',*map(int,[bits,reads,size,count,retain,w,h]),*map(len,args[:4]))+b''.join(args)
    return Path('oracle/cache.lsrk').read_text()+'\npub fn test_web_images_stock_cache() -> u32:\n\treturn web_images_stock('+literal(data)+')\n'

def resources(literal):
    code=Path('oracle/resource.lsrk').read_text()
    for i,line in enumerate(Path('oracle/resources.tsv').read_text().splitlines()):
        data,words,text,want=line.split('\t')
        if i%10==0:
            if i: code+='\treturn 0\n'
            code+=f'\npub fn test_web_images_resource_{i}() -> u32:\n'
        s,w,t=[literal(bytes.fromhex(x)) for x in (data,words,text)]
        code+=f'\tif web_images_resource_case(data: {s}, words: {w}, expected: {t}, want: {want})!=0: return {i+1}\n'
    code+='\treturn 0\n'
    for i,line in enumerate(Path('oracle/stream.tsv').read_text().splitlines()):
        size,cut,want=line.split()
        if i%7==0:
            if i: code+='\treturn 0\n'
            code+=f'\npub fn test_web_images_stream_{i}() -> u32:\n'
        code+=f'\tif not web_images_chunk_case(data: {literal(bytes(range(int(size))))}, expected: b"{want}", cut: {cut}): return {i+1}\n'
    return code+'\treturn 0\n'

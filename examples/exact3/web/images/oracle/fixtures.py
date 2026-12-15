from pathlib import Path
from struct import pack

def fixtures(literal):
    data=bytearray()
    for line in Path('oracle/fixtures.tsv').read_text().splitlines():
        op,flags,*fields=line.split('\t')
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
    return code

def cache(literal):
    data=bytearray()
    for line in Path('oracle/cache.tsv').read_text().splitlines():
        bits,raw,reads,size,count,digest,path,retain,w,h,name,framed=line.split('\t')
        args=[bytes.fromhex(raw),bytes.fromhex(name),digest.encode(),path.encode(),framed.encode()]
        data+=pack('<11I',*map(int,[bits,reads,size,count,retain,w,h]),*map(len,args[:4]))+b''.join(args)
    return Path('oracle/cache.lsrk').read_text()+'\npub fn test_web_images_stock_cache() -> u32:\n\treturn web_images_stock('+literal(data)+')\n'

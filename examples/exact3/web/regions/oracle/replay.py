import json
from pathlib import Path

def b(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s.encode())+'"'

def boolean(v):
    return str(v).lower()

def strings(name,call,want):
    return f'''pub fn test_web_regions_{name}() -> bool:
	var dst: FixedArray[u8,{max(1,len(want.encode()))}]=fixed_new()
	var info: FixedArray[u32,1]=fixed_new()
	let n={call.replace("DST","edit dst: dst.as_mut_slice()")}
	return n=={len(want.encode())} and dst.as_slice().eq_at(0,{b(want)})
'''

def replay(rows):
    for i,row in enumerate(rows):
        kind,*args=row
        name=kind+str(i)
        if kind in ('template','boot'):
            press,flags,want=args
            if kind=='template':
                if flags not in (0,1,3,5,9,17,25,31): continue
                call=f'web_regions_loader_template(press: {boolean(press)}, flags: {flags}, compact: false, DST)'
            else:
                if flags not in (0,1,3,4,7,8,12,16,23,24,31,32,48,63): continue
                kernel=b('a"<-->\u2028')
                data=b("const rows=['π'];" if press else "const full=[];")
                call=f'web_regions_loader(kernel: {kernel}, manifest: {data}, hints: b"hint();", capture: b"capture();", press: {boolean(press)}, flags: {flags}, DST, edit detail: info.as_mut_slice())'
            yield strings(name,call,want)
        elif kind=='sri':
            path,*results=args
            for fn,want in zip(['sri','verified','declaration'],results):
                key="kernel" if fn=="declaration" else "path"
                yield strings(fn+str(i),f'web_regions_{fn}({key}: {b(path)}, DST)',want)
        elif kind=='share':
            sh,docs,routes,want=args
            yield f'pub fn test_web_regions_{name}() -> bool:\n\treturn web_regions_share_url(shells: {sh}, documents: {docs}, routes: {routes})=={boolean(want)}\n'
        elif kind=='overlap':
            path,file,want=args
            yield f'pub fn test_web_regions_{name}() -> bool:\n\treturn web_regions_overlap(path: {b(path)}, file: {b(file)})=={int(want)}\n'

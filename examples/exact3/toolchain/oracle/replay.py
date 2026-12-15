import json
from pathlib import Path

def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def replay(rows):
    out = []
    for i,(kind,path,data,err) in enumerate(rows):
        if err:
            code, reason, fix = err
            assert code=='toolchain.payload-invalid' and fix
            a,b = reason.encode(),fix.encode()
        else:
            a,b = b'',b''
        n=len(a)+len(b)
        out.append(f'''
pub fn test_xtc_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	dst[{n}]=171
	let size=xtc_check(kind: {kind}, data: {literal(bytes.fromhex(data))}, path: {literal(path.encode())}, edit dst: dst.as_mut_slice().take_mut({n}))
	if size!={(len(b)<<32)+len(a)} or dst[{n}]!=171: return false
	return dst.as_slice().eq_at(0,{literal(a+b)})
''')
    return ''.join(out)

def tree_packets(rows):
    import struct, stat
    def u32(x):
        return struct.pack('<I',x)
    packets=[]
    for c,target,strict,entries,error in rows:
        dirs={'':{}}
        for path,mode,data in entries:
            prefix=''
            for part in path.split('/'):
                child=prefix+'/'+part if prefix else part
                dirs[prefix][child]=(mode,bytes.fromhex(data)) if child==path else (2,b'')
                if child!=path or mode==2:
                    dirs.setdefault(child,{})
                prefix=child
        pool=bytearray(u32(0))
        script=bytearray()
        capacity=32
        def put(x):
            p=len(pool)
            pool.extend(u32(len(x))+x)
            return p
        def emit(op,path,result=0,mode=0,ptr=0):
            script.extend(struct.pack('<6I',op,path,result,mode,ptr,len(pool)))
        def walk(path,ptr,remaining):
            nonlocal capacity
            emit(2,ptr,1)
            names={}
            for child in sorted(dirs[path]):
                if 32+remaining+len(names)>=capacity:
                    emit(1,ptr)
                    capacity*=2
                names[child]=put(child.encode())
                emit(12,ptr,1,0,names[child])
            if 32+remaining+len(names)>=capacity:
                emit(1,ptr)
                capacity*=2
            emit(12,ptr)
            emit(3,ptr)
            for i,child in enumerate(sorted(names)):
                at=names[child]
                mode,data=dirs[path][child]
                filetype={1:stat.S_IFLNK,2:stat.S_IFDIR,3:stat.S_IFREG}[mode&7]
                emit(4,at,0,filetype | (0o755 if mode&8 else 0o644))
                if mode==2: walk(child,at,remaining+len(names)-1-i)
                elif mode&7==3: emit(8,at,0,0,put(data))
        walk('',0,0)
        want=b''
        size=0
        if error:
            code,reason,fix=error
            assert code in ('toolchain.payload-invalid','toolchain.manifest-mismatch')
            a,b=reason.encode(),(fix or '').encode()
            want=a+b
            size=len(a)+(len(b)<<32)+((code=='toolchain.manifest-mismatch')<<63)
        assert len(pool)<=8192
        packets.append([(bytes([c,strict])+target.encode()).hex(),script.hex(),pool.hex(),str(size),want.hex()])
    return packets

def replay_walk(packets):
    out=[]
    for i,(x,s,p,size,w) in enumerate(packets):
        n=len(w)//2
        out.append(f'''
pub fn test_xtc_directory_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	dst[{n}]=171
	let size=xtc_trial(input: {literal(bytes.fromhex(x))}, script: {literal(bytes.fromhex(s))}, arena: {literal(bytes.fromhex(p))}, edit dst: dst.as_mut_slice().take_mut({n}))
	if size!={size} or dst[{n}]!=171: return false
	return dst.as_slice().eq_at(0,{literal(bytes.fromhex(w))})
''')
    return ''.join(out)

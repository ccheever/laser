"""Host file transport, compiler invocation and ABI buffers for the K generator."""
from pathlib import Path
import ctypes as c
import os, subprocess
S=Path(os.environ['S'])
R=Path(os.environ['R'])/'kernel/schema'
laser=os.environ['LASER']
class View(c.Structure):
    _fields_=[('data',c.c_void_p),('n',c.c_uint32)]
def view(data):
    return View(c.addressof(data),len(data))
def library(name,modules):
    path=S/(name+'.lsrk')
    path.write_text('\n'.join(Path(m+'.lsrk').read_text() for m in modules))
    folder=S/name
    folder.mkdir(exist_ok=True)
    subprocess.run([laser,'test',path,'--target=native64'],check=True)
    with (S/(name+'.log')).open('w') as log:
        subprocess.run([laser,'build',path,'--release','--lean','--target=native64','--emit-abi',folder],stdout=log,check=True)
    subprocess.run(['clang','-ffp-contract=off','-std=c11','-O3','-fPIC','-shared',folder/(name+'.c'),'-o',folder/'gen.dylib'],check=True)
    return c.CDLL(str(folder/'gen.dylib'))
def run(fn,*args,ret=c.c_uint32):
    result=ret()
    status=fn(*(view(x) for x in args),c.byref(result))
    if status: raise RuntimeError((fn,status))
    return result.value
def buf(data):
    return c.create_string_buffer(data,len(data))
def emit(lib,rom,digest):
    out=(c.c_ubyte*(4*len(rom)+128))()
    size=c.c_uint32()
    data=buf(rom)
    status=lib.laser_sc_source(view(data),c.c_uint64(digest),view(out),c.byref(size))
    if status or not 0<size.value<=len(out): raise RuntimeError(('sc_source',status,size.value))
    return bytes(out[:size.value])
def generate(probe=None):
    base=['types','vendor/base/text','vendor/base/number','oracle/base_tests','common','numbers']
    lib=probe or library('reader',base+['build/json','build/emit'])
    raw=buf((R/'../tables/schema.json').read_bytes())
    dst=(c.c_ubyte*(4*len(raw)))()
    refs=(c.c_uint32*8192)()
    n=run(lib.laser_sc_compile,raw,dst,refs)
    if not n: raise ValueError('schema parse failed')
    rom=bytes(dst[:n])
    typed=run(lib.laser_sc_compile_schema,raw,dst,refs)
    if typed!=n or bytes(dst[:typed])!=rom: raise ValueError('typed schema reader differed')
    print('typed schema reader matched',flush=True)
    (S/'table.bin').write_bytes(rom)
    print('indexed bytes',n,flush=True)
    paths=['build.rs','build/schema_types.rs','build/tables.rs','../style/build.rs','../style/build/codec.rs','../style/src/style/calc/wire.rs','../style/src/style/calc/parse.rs','../style/src/style/relative.rs','../style/src/style/relative/wire.rs','../style/src/style/grid.rs','../style/src/style/grid/parse.rs','../style/src/wire/codec.rs']
    files=buf(b''.join(p.encode()+b'\0'+(R/p).read_bytes()+b'\0' for p in paths))
    (S/'audit_rom.lsrk').write_bytes(emit(lib,rom,0))
    audit=probe or library('audit',[str(S/'audit_rom')]+base+['build/rows','build/digest','vocabulary','node','metrics','symbols','build/tables','build/roles','build/scale','build/validate','build/lengths','build/scale_checks','build/audit'])
    reason=run(audit.laser_sc_validate,buf((R/'../tables/scale-measured.md').read_bytes()))
    if reason: raise ValueError(f'schema validation failed at rule {reason}')
    if run(audit.laser_sc_validate,buf(b'no source entries'))!=12:
        raise ValueError('scale with absent bindings was not refused')
    print('schema validation passed, missing scale document refused')
    image=(c.c_ubyte*(len(raw)+len(files)+1024))()
    for malformed in [b'path', b'path\0unterminated']:
        if run(audit.laser_sc_canonical,buf(malformed),image)!=0:
            raise ValueError('unterminated codec field accepted')
    length=run(audit.laser_sc_canonical,files,image)
    if not length: raise ValueError('digest input')
    preimage=bytes(image[:length])
    (S/'digest.bin').write_bytes(preimage)
    digest=run(audit.laser_sc_sha,buf(preimage),ret=c.c_uint64)
    print('digest',hex(digest))
    (S/'rom.lsrk').write_bytes(emit(lib,rom,digest))

if __name__=='__main__':
    generate()

"""Lower each recorded std::fs call to a checked open/read/write/close trace."""
from pathlib import Path
import struct
import os

def extract_stage(work):
    source=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/reuse.rs').read_text()
    start=source.index('    let api = out.join("HostAPI")')
    end=source.index('    let mut command = Vec::new()',start)
    code=Path('oracle/stage.rs').read_text().replace('STAGE_BODY',source[start:end])
    (work/'stage.rs').write_text(code)

def test_stage(i,data,want,literal):
    case=data[0]
    p=1
    log=bytearray()
    seq=0
    lines=[]
    def take():
        nonlocal p
        n=int.from_bytes(data[p:p+4],'little')
        p+=4
        v=data[p:p+n]
        p+=n
        return v
    def event(op,arg=b'',flags=0,offset=0,count=None,raw=0,err=0,payload=b''):
        nonlocal seq
        handle=1 if op in (3,8,13) else 0xffffffff
        n=len(log)
        count=len(arg) if count is None else count
        head=f'at_packages_interfaces(generation: 7, log: log.take({n}), edit req: req.as_mut_slice(), edit dst: b.as_mut_slice()'
        if arg and seq==0:
            lines.append(f'if {head}.take_mut({len(arg)-1}))!= -{len(arg)}: return false')
        lines.append(f'if {head})!={len(arg)} or req[0]!=7 or req[1]!={seq} or req[2]!={op} or req[3]!={handle} or req[5]!={offset} or req[6]!={count} or req[7]!={flags}: return false')
        if arg:lines.append(f'if not b.as_slice().eq_at(0,{literal(arg)}): return false')
        log.extend(struct.pack('<8QI',7,seq,op,handle,raw,err,n+64,len(payload),len(payload)))
        log.extend(payload)
        seq+=1
    while p<len(data):
        op,mode,failed=data[p:p+3]
        p+=3
        name=take()
        body=take()
        if op==6:
            event(6,name,err=failed,payload=b'mkdir' if failed else b'')
            continue
        read=op==8
        error=b'read failed' if read else b'write failed'
        if failed and read and case!=10:
            event(2,name,mode,err=2,payload=error)
            continue
        event(2,name,mode,raw=1)
        if case==10 and failed:
            event(8,count=16384,err=5,payload=error)
            event(3)
            continue
        off=0
        if case==8 and body:
            if read:event(8,count=16384,err=4,payload=b'interrupted')
            else:event(13,body,err=4,payload=b'interrupted')
        while off<len(body):
            size=min(2 if case==8 else len(body),len(body)-off)
            if read:event(8,count=16384,offset=off,raw=size,payload=body[off:off+size])
            elif failed:
                event(13,body[off:],offset=off,err=5,payload=error)
                break
            else:event(13,body[off:],offset=off,raw=size)
            off+=size
        if read:event(8,count=16384,offset=off)
        event(3)
    lines.append(f'if at_packages_interfaces(generation: 7, log:, edit req: req.as_mut_slice(), edit dst: b.as_mut_slice())!={len(want)} or req[2]!=0 or req[1]!={seq} or req[7]!={3 if want.startswith(b"read ") else 2 if want else 0}: return false')
    if want:lines.append(f'if not b.as_slice().eq_at(0,{literal(want)}): return false')
    lines.append('return at_packages_interfaces(generation: 8, log:, edit req: req.as_mut_slice(), edit dst: b.as_mut_slice())==AT_PACKAGES_INVALID')
    return f"""pub fn test_at_{i}() -> bool:
	facets fuel
	var b: FixedArray[u8,128]=fixed_new()
	var req: FixedArray[u64,8]=fixed_new()
	let log={literal(log)}
	"""+'\n\t'.join(lines)+'\n'

def extract_driver(work):
    source=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/reuse.rs').read_text()
    swift=source[source.index('fn cache_flags('):source.index('/// Give each')]
    clock=source[source.index('pub fn clock_object('):source.index('/// Build against')]
    code=Path('oracle/driver.rs').read_text().replace('SWIFT_BODY',swift).replace('CLOCK_BODY',clock)
    (work/'driver.rs').write_text(code)

def extract_paths(work):
    source=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/reuse.rs').read_text()
    api=source.split('let api = ',1)[1].split(';',1)[0]
    body=source[source.index('fn cache_flags('):source.index('#[cfg(')]
    code=Path('oracle/paths.rs').read_text().replace('REUSE_BODY',body).replace('API_PATH',api)
    (work/'paths.rs').write_text(code)

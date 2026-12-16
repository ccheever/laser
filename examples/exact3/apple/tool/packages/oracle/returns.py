"""Build paired normal and fallback specializations of every used ABI entry.

The expected answer comes from the Rust harvest or from a primitive host
operation. A separate scratch binding changes its scalar return just after
the foreign call. A copy that discards that scalar and publishes the
reference answer must fail the exact same challenge. No production caller
receives the perturbed scalar.
"""
from pathlib import Path
import hashlib,re,subprocess
from directory import trace

def controls(required):
    rows={}
    for stem in ['vectors','images','stage','driver','paths','ownership']:
        for line in Path('oracle',stem+'.tsv').read_text().splitlines():
            name,s,w=line.split('\t')
            rows.setdefault(name,[]).append((bytes.fromhex(s),bytes.fromhex(w)))
    def case(kind,pred=lambda s,w: True):
        return next((s,w) for s,w in rows[kind] if pred(s,w))
    def data(b):
        return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
    def boolean(b):return str(bool(b)).lower()
    entries={}
    for symbol in sorted(required):
        key=symbol.removeprefix('at_packages_')
        check=''
        dst='&mut dst'
        if key in ['selected','local_views','can_reuse']:
            args,idx={'selected':('0,0',0),'local_views':('0',1),'can_reuse':('0,0,false',2)}[key]
            answer=boolean(case('flags',lambda s,w:s[0]==0)[1][idx])
        elif key=='has_local':
            s,w=case(key)
            args,answer=data(s[1:]),str(w[0])
        elif key=='version':
            s,w=case(key,lambda s,w:bool(w))
            args,answer=data(s[1:])+',&mut [0;3]','true'
        elif key in ['framework_name','nested']:
            args='b"App"' if key=='framework_name' else 'b"app"'
            answer='true'
        elif key=='visit':
            args,answer='b"/app",b"",&mut [0;16],&mut [1,0,0]','0'
        elif key=='order':
            args,answer='1,b"x",b"",&mut [1,0,0,1,0]','0'
        else:
            if key in ('at_discover_swift_sources','entries'):
                s,w=case('directory',lambda s,w:s[0]==2 and bool(s[1])==(key!='entries'))
                log,_=trace(s[0],s[1])
                args,w=f'1,{data(log)},&mut [0;8],{dst}',w[1:]
            elif key=='at_ledger_live_symbols':
                args='b"",&mut dst'
                w=b'\x01link map lacks live symbols. Rebuild the device product.'
            elif key=='interfaces':
                args='7,b"",&mut [0;8],&mut dst'
                w=b'HostAPI'
            elif key=='sdk_directory':
                s,w=case(key)
                i=5+int.from_bytes(s[1:5],'little')
                args=f'{data(s[5:i])},{data(s[i:])},{dst}'
            elif key in ('resolve','at_macos'):
                s,w=case('resolve',lambda s,w:s[0]==int(key=='at_macos'))
                args=('0,' if key=='resolve' else '')+data(s[1:])+','+dst
            elif key=='at_sign_frameworks':
                s,w=case('sign')
                args=f'{data(s[1:])},b"-",{boolean(s[0])},{dst}'
            elif key=='pump':
                s,w=case(key,lambda s,w:bool(w))
                args=f'{s[0]},{dst}'
            elif key in ('link','sdk_build','url_schemes'):
                label={'link':'graph','sdk_build':'manifest'}.get(key,key)
                s,w=case(label,lambda s,w:bool(w) and (key!='link' or s[0]==2) and not w.startswith((b'invalid',b'unsupported')))
                args=data(s[1:])+','+dst
            else:
                kind='host' if key=='at_host_object' else key
                s,w=case(kind,lambda s,w:bool(w))
                args=f'{s[0]},{data(s[1:])},{dst}'
            answer=str(len(w))
            check=f'assert_eq!(&dst[..{len(w)}],{data(w)});'
        entries[symbol]=(args,answer,check)
    return entries

def verify(work,required):
    entries=controls(required)
    abi=(work/'abi/packages.rs').read_text()
    tests=[]
    for name,(args,value,check) in entries.items():
        start=abi.index('pub fn '+name+'(')
        end=abi.index('\n}',start)
        body=abi[start:end]
        flip='!out_ret' if value in ('true','false') else 'out_ret ^ 1'
        assert body.count('Ok(out_ret)')==1
        # Both specializations still invoke K. Only the bypass ignores its return.
        body=body.replace(name+'(',name+'<const BYPASS:bool>(',1)
        body=body.replace('Ok(out_ret)',f'''if crate::MARK.load(std::sync::atomic::Ordering::Relaxed) {{out_ret={flip};}}
    if BYPASS {{ return Ok({value}); }}
    Ok(out_ret)''')
        abi=abi[:start]+body+abi[end:]
        tests.append(f'''
fn probe_{name}<const BYPASS:bool>() {{
    let mut dst=[0u8;65536];
    MARK.store(false,Ordering::Relaxed);
    let normal=ffi::{name}::<BYPASS>({args}).unwrap();
    assert_eq!(normal,{value},"wrong reference {name}");
    {check}
    MARK.store(true,Ordering::Relaxed);
    let altered=ffi::{name}::<BYPASS>({args}).unwrap();
    assert_ne!(normal,altered,"discarded {name}");
}}
#[test] fn {name}() {{probe_{name}::<BYPASS>();}}
''')
    # Keep both specializations in a single binary and run each through
    # the test runner. A missing name, trap or unrelated panic earns no credit.
    driver='use std::sync::atomic::{AtomicBool,Ordering};\nstatic MARK:AtomicBool=AtomicBool::new(false);\n'
    driver+=abi+'\n'+''.join(tests).replace('::<BYPASS>();}', '::<false>();}')
    driver+='\n'.join(f'#[test] fn omitted_{name}() {{probe_{name}::<true>();}}' for name in entries)
    (work/'control.rs').write_text(driver)
    subprocess.run(['rustc','--test','--edition=2021','-Awarnings','control.rs','-L','.','-lstatic=packages'],cwd=work,check=True)
    def test(*args):
        r=subprocess.run(['./control','--test-threads=1',*args],cwd=work,text=True,capture_output=True)
        return r.returncode,r.stdout+r.stderr
    code,good=test('--skip','omitted_')
    assert code==0 and good.count(' ... ok')==len(entries),good[-1800:]
    code,bad=test('omitted_')
    assert code==101 and bad.count(' ... FAILED')==len(entries),bad[-1200:]
    for name in entries:
        assert f'test omitted_{name} ... FAILED' in bad and f'discarded {name}\n' in bad,name
    return dict(entries=list(entries),normal=good.count(' ... ok'),refused=bad.count(' ... FAILED'),
                source_sha256=hashlib.sha256(driver.encode()).hexdigest())

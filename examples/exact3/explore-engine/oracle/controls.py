"""Independent controls for the compiled Rust adapter.

The ordinary Cargo trace proves entry, but a trace alone also accepts an
adapter which calls K for show. Lock the reviewed call sites and all of
their consumers. Exercise the lock with a stock-result substitution for
each binding, and run an independent output canary through Display.
"""
from pathlib import Path
import hashlib, re, json, subprocess as sp, os

ADAPTER=Path('oracle/adapter')
LOCK=Path('oracle/adapter.json')
ENTRY=re.compile(r'\b((?:ee_\w+|model_session|base_digits))\s*\(')

def sources():
    return {p.name:p.read_text() for p in sorted(ADAPTER.glob('*.rs'))}

def inventory(files):
    entries={}
    for path,text in files.items():
        for name in set(ENTRY.findall(text)):
            entries.setdefault(name,[]).append(path)
    return {name:sorted(paths) for name,paths in sorted(entries.items())}

def manifest(files):
    return dict(entries=inventory(files),sha256={
        p:hashlib.sha256(s.encode()).hexdigest() for p,s in files.items()})

def verify(files,required):
    locked=json.loads(LOCK.read_text())
    seen=manifest(files)
    if seen!=locked or set(seen['entries'])!=required:
        raise ValueError('adapter call or consumer changed, review the stock substitutions and oracle/adapter.json')

def body(s,begin,end):
    a=s.index(begin)
    return s[a:s.index(end,a)]

def display(s):
    return body(s,'pub struct CannotTake','impl std::error::Error')

def stock_fmt(rust):
    return body((rust/'explore-engine/src/prepared.rs').read_text(),'write!(f, "Cannot take','\n')

def probe(work,rust):
    # Reach failure-only adapter branches without sabotaging an authored
    # contract. The two stock messages come from the pinned source.
    s=sources()
    stock=(rust/'explore-engine/src/fixture.rs').read_text()
    root=re.search(r'\.ok_or\(("Fixture needs a root")\)',stock)[1]
    mount=re.search(r'return Err\(("Mount the fixture [^"]+")',stock)[1]
    prepare=(rust/'explore-engine/src/prepared.rs').read_text()
    detail=re.search(r'format!\("\{app:\?\}: \{e:\?\}"\)',prepare)[0]
    src=work/'consumers.rs'
    # K is unmodified. Only the test caller changes the first output
    # byte, after a successful K return and before the real formatter.
    raw=display(s['prepared.rs'])
    call='ee_cannot_take(self.transition.as_bytes(), self.lacks.as_bytes(), &mut dst).unwrap();'
    assert raw.count(call)==1
    injected=raw.replace(call,call+"\n        dst[0] = b'!';")
    bypass=injected.replace('f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())',stock_fmt(rust))
    assert bypass!=injected
    src.write_text('''#![allow(unused,dead_code)]
include!(env!("K_BINDINGS"));
use ffi::*;
use exact_model::fixtures::Fixture;
use std::fmt;
''' + body(s['prepared.rs'],'pub(crate) fn fixture_error','fn decode(')
        +s['fixture.rs'][s['fixture.rs'].index('pub(crate) fn mount_reason'):]
        +f'''
mod real {{ use super::*; {raw} }}
mod control {{ use super::*; {injected} }}
mod discard {{ use super::*; {bypass} }}
fn main() {{
    let app=Fixture::Counter;
    let e="edge";
    assert_eq!(fixture_error(app,&format!("{{e:?}}")), {detail});
    assert_eq!(mount_reason(128), {root});
    assert_eq!(mount_reason(129), {mount});
    let mut buf=[0u8;24];
    let n=base_digits((-9i64) as u64,true,&mut buf).unwrap();
    assert_eq!(&buf[..n as usize],(-9i64).to_string().as_bytes());
    let before=real::CannotTake{{transition:"a".into(),lacks:"b".into()}}.to_string();
    let changed=control::CannotTake{{transition:"a".into(),lacks:"b".into()}}.to_string();
    let stock=discard::CannotTake{{transition:"a".into(),lacks:"b".into()}}.to_string();
    assert_eq!(before,stock);
    assert_eq!(changed,"!annot take a: b");
    assert_ne!(changed,stock);
    for a in ["", "a", "0123", "λ🙂文𐍈", &"é".repeat(32769)] {{
        for b in ["", "b", "ab🙂c", &"β".repeat(32768)] {{
            let expected=format!("Cannot take {{a}}: {{b}}");
            let mut parts=String::new();
            real::write_parts(&mut parts,a,b,4).unwrap();
            assert_eq!(parts,expected);
            assert_eq!(real::CannotTake{{transition:a.into(),lacks:b.into()}}.to_string(),expected);
        }}
    }}
}}
''')
    libs=json.loads((work/'control-libs.json').read_text())
    exe=work/'consumers'
    sp.run(['rustc','--edition=2024',src,'@'+str(work/'public.args'),'-L',work,'-lstatic=ee',
            '--extern','exact_model='+libs['exact_model'],'-o',exe],cwd=rust,check=True)
    with (work/'controls.log').open('wb') as log:
        sp.run([exe],stderr=log,check=True)

def substitution(files,name,original):
    """A build variant for each call site. Internal ABI helpers have no
    one-for-one Rust equivalent. Discard the call and transfer control to
    the unmodified implementation at the enclosing test-case boundary."""
    variants=dict(files)
    pattern=r'(?<!\w)(?:(?:crate::)?ffi::)?'+name+r'\s*\('
    for p,s in files.items():
        m=re.search(pattern,s)
        if not m: continue
        if name=='ee_cannot_take':
            old='f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())'
            assert s.count(old)==1
            variants[p]=s.replace(old,stock_fmt(original))
        else:
            level=1
            i=m.end()
            while level:
                level+=(s[i]=='(')-(s[i]==')')
                i+=1
            variants[p]=s[:m.start()]+'{ let _discarded = '+s[m.start():i]+'; crate::use_reference(_discarded) }'+s[i:]
        variants['lib.rs']+=FALLBACK
        return variants
    raise ValueError(name)

# Only in the negative variants. A Rust test worker's thread name is
# the fully qualified case. The fallback replays that exact case in the
# original workspace. The source check must reject it before execution.
FALLBACK = r'''
fn use_reference<T>(_discarded:T) -> T {
    let worker = std::thread::current();
    let status = std::process::Command::new("cargo")
        .current_dir(env!("RUST_TREE"))
        .args(["test", "--locked", "--offline", "--profile", "host-dev",
               "-p", "exact-explore-engine", "--", "--exact", worker.name().unwrap()])
        .status().unwrap();
    std::process::exit(status.code().unwrap());
}
'''

def build_controls(work,rust,required):
    # Type-check each complete changed adapter against the actual Cargo
    # libraries. A broken substitution cannot count as a refusal.
    files=sources()
    verify(files,required)
    libs=json.loads((work/'control-libs.json').read_text())
    tmp=work/'discard/src'
    tmp.mkdir(parents=True,exist_ok=True)
    apps=tmp.parent/'apps'
    if not apps.exists():
        apps.symlink_to(rust/'explore-engine/apps',target_is_directory=True)
    cmd=['rustc','--edition=2024','--emit=metadata','--crate-type=lib','--crate-name=discard',
         '-A','warnings','@'+str(work/'public.args'),tmp/'lib.rs','-o',tmp/'libdiscard.rmeta']
    for name in ('exact_core_engine exact_engine_api exact_explore exact_kernel_style exact_model '
                 'exact_plan exact_scene contract_syntax contract_types contract_analyze contract_lower toml').split():
        cmd.extend(['--extern',name+'='+libs[name]])
    refused=[]
    for name in inventory(files):
        changed=substitution(files,name,rust)
        assert inventory(changed)==inventory(files)
        for p,s in changed.items():
            dest=tmp/p
            if not dest.exists() or dest.read_text()!=s:
                dest.write_text(s)
        sp.run(cmd,cwd=rust,check=True)
        try:
            verify({p:(tmp/p).read_text().removesuffix(FALLBACK) for p in files},required)
        except ValueError:
            refused.append(name)
        else:
            raise AssertionError(name+' accepted a discarded answer')
    (work/'controls.json').write_text(json.dumps(refused))
    print('Discard variants built and refused',len(refused),flush=True)

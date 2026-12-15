"""Inject early returns into the generated Rust calls in the scratch overlay."""
import os,re,subprocess
from pathlib import Path

def guard(tmp,work,run,expected):
    binding=(work/'abi/kh.rs').read_text()
    dest=tmp/'plan/kernel-helpers/src'
    calls=set(re.findall(r'k::(kh_\w+)\(', '\n'.join(f.read_text() for f in dest.glob('*.rs'))))
    names=set(re.findall(r'^pub fn (kh_\w+)\(',binding,re.M))
    # kh_sha is a K-internal helper, reached by structure, shape and digest.
    assert names-calls=={'kh_sha'} and not calls-names,(names-calls,calls-names)
    def inject(m):
        name=m[1]
        value='u32::MAX' if name=='kh_next' else 'Default::default()'
        return m[0]+f'''
    if std::env::var("KH_SKIP").as_deref()==Ok("{name}") {{
        return Ok({value});
    }}
'''
    (dest/'guard.rs').write_text(re.sub(r'^pub fn (kh_\w+)\(.*?\{',inject,binding,flags=re.M))
    lib=dest/'lib.rs'
    previous=lib.read_text()
    try:
        lib.write_text(previous.replace('concat!(env!("OUT_DIR"), "/kh.rs")','"guard.rs"'))
        baseline=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=tmp)
        assert baseline==expected
        binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/vectors'
        refused={}
        for name in sorted(calls):
            p=subprocess.run([binary],cwd=tmp,env=dict(os.environ,KH_SKIP=name),
                            capture_output=True,text=True,timeout=60)
            if p.returncode:
                assert p.returncode==101 and 'panicked at' in p.stderr,(name,p.stderr)
                refused[name]='panic'
            elif p.stdout!=expected:
                refused[name]='vector difference'
        print('Rejected',len(refused),'of',len(calls),'early returns',flush=True)
        if calls-refused.keys():
            raise ValueError(f'Unobserved K bypasses: {sorted(calls-refused.keys())}')
        return refused
    finally:
        lib.write_text(previous)
        (dest/'guard.rs').unlink()

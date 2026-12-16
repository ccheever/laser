"""Perturb values after successful FFI calls and require the changes to escape."""
import os, subprocess
from pathlib import Path as P

# A separate process selects exactly one fault per invocation.
# Each edit changes what one K entry hands back while keeping its status,
# so an adapter that calls K and then returns Rust's own answer passes
# unchanged and is refused below and in bypass.py.
edits={
    'ce_canonical':'frame[0]^=0x40;',
    'ce_inspect_plan_options':'if opened {out_ret^=8;}',
    'ce_inspect_chunk':'if !dst.is_empty() {dst[0]^=0x40;}',
    'ce_inspect_work_start':'out_ret+=1;',
}

def instrument(code):
    for name,edit in edits.items():
        start=code.index('pub fn '+name+'(')
        pos=code.index('    Ok(out_ret)',start,code.index('\n}',start))
        change='    if std::env::var("CE_INSPECT_ALTER").as_deref()==Ok("'+name+'"){'+edit+'}\n'
        code=code[:pos]+change+code[pos:]
    return code

def challenge(work,run):
    # Compile beside the unmodified Rust method so the exact audit fault
    # (call K, discard the answer, then call that method) is representable.
    source=(work/'images.rs').read_text().split('fn main(){')[0]
    abi=instrument((work/'abi/inspect.rs').read_text())
    (work/'alter.rs').write_text(abi)
    source=source.replace('include!("abi/inspect.rs")','include!("alter.rs")')
    source+=P('oracle/canary.rs').read_text()
    (work/'canary.rs').write_text(source)
    run('rustc','--edition=2021','-O','canary.rs','-L','abi','-lstatic=inspect',cwd=work)
    refused=[]
    for name in edits:
        env=dict(os.environ,CE_INSPECT_ALTER=name)
        def trial(*args):
            return subprocess.run([work/'canary',*args],cwd=work,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        good=trial()
        assert good.returncode==0,(name,good.stdout[-1200:])
        bad=trial('discard')
        assert bad.returncode and 'adapter discarded K output' in bad.stdout,(name,bad.stdout[-1200:])
        refused.append(name)
    return refused

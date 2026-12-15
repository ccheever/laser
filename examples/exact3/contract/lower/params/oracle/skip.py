"""Negative controls at the safe generated ABI boundary, one export per run."""
import re
import subprocess

def instrument(work, adapter):
    calls=set()
    for path in [adapter/'run.py', *adapter.glob('*.rs')]:
        calls.update(re.findall(r'cl_ffi::(cl_\w+)\(',path.read_text()))
    abi=(work/'abi/params.rs').read_text()
    for name in sorted(calls):
        signature=re.search(r'(?m)^pub fn '+name+r'\(.*? \{$',abi)[0]
        # Return a successful default without writing the output slices.
        # Never alter the reference, the library or the integration build.
        abi=abi.replace(signature,signature+f'''
    if crate::skipping("{name}") {{
        eprintln!("bypassed {name}");
        return Ok(Default::default());
    }}''')
    (work/'faults.rs').write_text(abi)
    return sorted(calls)

def check(work, calls):
    def run(name):
        result=subprocess.run(['./generated',name],cwd=work,capture_output=True,text=True,timeout=30)
        (work/('skip-'+name+'.log')).write_text(result.stdout+result.stderr)
        return result
    control=run("control")
    if control.returncode: raise RuntimeError(control.stderr[-1500:])
    survived=[]
    for name in calls:
        result=run(name)
        if not result.returncode or 'bypassed '+name not in result.stderr or 'panicked at' not in result.stderr:
            survived.append(name)
    if survived: raise RuntimeError(f'Uncaught adapter bypasses {survived}')
    print('Adapter bypasses rejected',len(calls),flush=True)
    return calls

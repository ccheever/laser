"""Negative controls at the safe generated ABI boundary, one export per run."""
import re
import subprocess

from collections import Counter


def required(adapter):
    # This inventory is independent of the adapter under test. Multiplicity
    # matters for exports reached from more than one forwarding site.
    sites = Counter()
    suites = {}
    for row in (adapter/'required.tsv').read_text().splitlines():
        if row.startswith('#'):
            continue
        file, name, *tests = row.split('\t')
        sites[file, name] += 1
        suites[name] = set(tests)
    observed = Counter()
    for path in [adapter/'run.py', *adapter.glob('*.rs')]:
        for name in re.findall(r'cl_ffi::(cl_\w+)\(',path.read_text()):
            observed[path.name, name] += 1
    if sites != observed or not sites:
        raise RuntimeError(f'K call inventory mismatch: missing {sites-observed}, extra {observed-sites}')
    return suites


def instrument(work, adapter):
    calls=sorted(required(adapter))
    abi=(work/'abi/params.rs').read_text()
    exports=set(re.findall(r'(?m)^pub fn (cl_(?:params|var_tokens|motion|scale)_\w+)\(',abi))
    # The scalar resolver is K-only. The Rust adapter uses the indexed version.
    if exports != set(calls) | {'cl_params_resolve'}:
        raise RuntimeError(f'Unexpected generated interface: {exports ^ set(calls)}')
    for i, name in enumerate(calls):
        pattern = r'(?m)(    let st = unsafe \{ laser_'+name+r'\(.*\n    LaserError::from_status\(st\)\?;)'
        abi, n = re.subn(pattern,lambda m: m[1]+f'\n    crate::observed({i});',abi)
        if n!=1:
            raise RuntimeError(f'Missing generated call for {name}')
        signature=re.search(r'(?m)^pub fn '+name+r'\(.*? \{$',abi)[0]
        # Return a successful default without writing the output slices.
        # Never alter the reference, the library or the integration build.
        abi=abi.replace(signature,signature+f'''
    if crate::skipping("{name}") {{
        eprintln!("bypassed {name}");
        return Ok(Default::default());
    }}''')
    abi += '\npub const EXPECTED: &[&str] = &[' + ','.join('"'+name+'"' for name in calls) + '];\n'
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

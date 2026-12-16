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


altered={
    "cl_scale_declared":"out_ret=0;",
    "cl_scale_tuples":"out_ret=0;",
    "cl_motion_names":"out_ret=0;",
    "cl_motion_sites":"out_ret=0;",
    "cl_params_callbacks":"out_ret = 0;",
    "cl_params_component":"out_ret = 0;",
    "cl_var_tokens_names":"out_ret = 0;",
    "cl_var_tokens_candidates":"out_ret = 0;",
    "cl_var_tokens_own":"out_ret = false;",
    "cl_var_tokens_elements":"out_ret = false;",
    "cl_params_sites":"out_ret = false;",
    "cl_params_metadata":"out_ret = 0;",
    "cl_params_written":"out_ret = 0;",
    "cl_params_findings":"out_ret = 0;",
    "cl_scale_evaluate":"out_ret ^= 1;",
    "cl_scale_shadow_reason":"out_ret = 0;",
    "cl_scale_column":"out_ret = 0;",
    "cl_motion_timing":"out_ret = 0;",
    "cl_var_tokens_package":"out_ret = 0;",
    "cl_var_tokens_kinds":"out_ret = 0;",
    "cl_params_checked":"out_ret = 0;",
    "cl_params_pick":"out_ret = u32::MAX;",
    "cl_params_material":"out_ret = 0;",
    "cl_motion_rows":"out_ret = 0;",
    "cl_params_parts":"out_ret = 0;",
    "cl_params_publish":"if !bodies.is_empty() { bodies[0]=u32::MAX; }",
    "cl_var_tokens_scan":"out_ret = 0;",
    "cl_params_file":"if !present.is_empty() { present[0] ^= 1; }",
    "cl_motion_design":"out_ret ^= 1;",
    "cl_motion_order":"if out_ret > 0 { out_ret -= 1; }",
    "cl_params_styles":"owners[0] ^= 1;",
    "cl_params_visits":"nodes[0] ^= 1;",
    "cl_var_tokens_cache":"job[0] ^= 1;",
    "cl_var_tokens_carried":"selected[0] ^= 1;",
    "cl_params_probe":"plan[0] ^= 1;",
    "cl_params_stem":"dst[0] ^= 1;",
}

def instrument(work, adapter):
    calls=sorted(required(adapter))
    abi=(work/'abi/params.rs').read_text()
    exports=set(re.findall(r'(?m)^pub fn (cl_(?:params|var_tokens|motion|scale)_\w+)\(',abi))
    # The indexed resolver and shared design service call these two helpers internally.
    if exports != set(calls) | {'cl_params_resolve','cl_motion_tokens_and_var_tokens'}:
        raise RuntimeError(f'Unexpected generated interface: {exports ^ set(calls)}')
    for i, name in enumerate(calls):
        pattern = r'(?m)(    let st = unsafe \{ laser_'+name+r'\(.*\n    LaserError::from_status\(st\)\?;)'
        abi, n = re.subn(pattern,lambda m: m[1]+f'\n    crate::observed({i});',abi)
        if n!=1:
            raise RuntimeError(f'Missing generated call for {name}')
        if name=='cl_params_token_name':
            # F-B keeps the call but discards its bytes. Change only the
            # returned bytes after the real receipt, never the Rust oracle.
            mark=f'crate::observed({i});'
            assert abi.count(mark)==1
            abi=abi.replace(mark,mark+"""
    if crate::skipping("corrupt-token") && out_ret > 0 && out_ret as usize <= dst.len() {
        eprintln!("altered token");
        dst[0] ^= 1;
    }""")
        if name in altered:
            mark=f'crate::observed({i});'
            assert abi.count(mark)==1
            abi=abi.replace(mark,mark+f"""
    if crate::skipping("alter-{name}") {{
        eprintln!("altered {name}");
        {altered[name]}
    }}""")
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
    corrupt=run("corrupt-token")
    if not corrupt.returncode or 'altered token' not in corrupt.stderr or 'assertion' not in corrupt.stderr:
        raise RuntimeError('Adapter ignored the altered token name')
    print('Altered token result rejected',flush=True)
    for name in altered:
        result=run('alter-'+name)
        if not result.returncode or 'altered '+name not in result.stderr or 'assertion' not in result.stderr:
            raise RuntimeError('Ignored changed K answer for '+name)
    print('Altered shared results rejected',len(altered),flush=True)
    survived=[]
    for name in calls:
        result=run(name)
        if not result.returncode or 'bypassed '+name not in result.stderr or 'panicked at' not in result.stderr or 'missing K receipt' in result.stderr:
            survived.append(name)
    if survived: raise RuntimeError(f'Uncaught adapter bypasses {survived}')
    print('Adapter bypasses rejected',len(calls),flush=True)
    return calls

def check_removed(work, adapter):
    """Replacing any forwarding site by a Rust expression must not shrink the gate."""
    import shutil
    import tempfile
    removed = []
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        copy = work / scratch / 'adapter'
        shutil.copytree(adapter, copy)
        required(copy)
        for path in sorted([copy/'run.py', *copy.glob('*.rs')]):
            src = path.read_text()
            for call in re.finditer(r'cl_ffi::(cl_\w+)\(', src):
                path.write_text(src[:call.start()] + 'rust_answer(' + src[call.end():])
                try:
                    required(copy)
                except RuntimeError as failure:
                    if call[1] not in str(failure):
                        raise
                    removed.append(path.name+' '+call[1])
                else:
                    raise RuntimeError(f'Undetected removal of {call[1]}')
                finally:
                    path.write_text(src)
    print('Missing forwarding sites rejected',len(removed),flush=True)
    return removed

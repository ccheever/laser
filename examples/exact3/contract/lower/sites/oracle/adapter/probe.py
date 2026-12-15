"""Prove each public K operation is reached by the adapted vector harvest."""
import os, re, shutil, subprocess
from pathlib import Path

here=Path(__file__).resolve().parent
src=here.parent.parent

def prepare(work,run):
    os.environ.update(CL_SITES_LIB=str(work), RUSTC_WRAPPER=str(here/'wrapper.py'),
        CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib']))
    # Only the scratch binding gets probes. Keep all generated length checks,
    # native calls and status handling. A bypass writes no success marker.
    code=(work/'abi/sites.rs').read_text()
    parts=(src/'sources.txt').read_text().splitlines()
    entries=sorted(re.findall(r'@export_abi\s+pub fn (cl_\w+)\(',
                              '\n'.join((src/p).read_text() for p in parts)))
    for name in entries:
        start=code.index('pub fn '+name+'(')
        at=code.index('    let st = unsafe { laser_'+name+'(',start)
        end=code.index('    Ok(out_ret)',at)
        before=f'''    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("CL_BYPASS").as_deref()==Ok("{name}")) {{
        return Ok(Default::default());
    }}
'''
        after=f'''    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {{
        if let Some(dir) = std::env::var_os("CL_OBSERVE") {{
            std::fs::write(std::path::Path::new(&dir).join("{name}"), b"returned").unwrap();
        }}
    }});
'''
        code=code[:at]+before+code[at:end]+after+code[end:]
    (work/'observed.rs').write_text(code)
    run('ffi','rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024',
        '-O','observed.rs','-L','.','-l','static=sites','-o','libcl_ffi.rlib')
    return entries

def check_calls(work,run,entries,expected,add_vectors):
    overlay=work/'origin'
    lower=overlay/'contract/lower/src'
    add_vectors(lower)
    # Cargo supplies the test executable location, including on toolchains
    # without a profile/deps directory. Only run the private harvest here.
    command=['cargo','test','--offline','--locked','-p','contract-lower','--lib',
             '--no-run','--message-format=json']
    import json
    log=run('probe_build',*command,cwd=overlay)
    binaries=[row['executable'] for line in log.splitlines() if line.startswith('{')
              and (row:=json.loads(line)).get('executable') and row['target']['name']=='contract_lower']
    binary,=binaries
    compiled=re.findall(r'COMPILED (.*)',(work/'reference.log').read_text())
    assert compiled
    def trial(skip):
        path=work/'observations'
        if path.exists(): shutil.rmtree(path)
        path.mkdir()
        result=subprocess.run([binary,'--exact','sites_vectors::harvest_sites','--nocapture'],
            cwd=lower.parent,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
            env=dict(os.environ,CL_OBSERVE=str(path),CL_BYPASS=skip))
        (work/('probe_'+(skip or 'normal')+'.log')).write_text(result.stdout)
        hits={p.name for p in path.iterdir()}
        answers=''.join(row+'\n' for row in re.findall(r'VECTOR (.*)',result.stdout))
        matches=(result.returncode==0 and answers==expected
                 and re.findall(r'COMPILED (.*)',result.stdout)==compiled)
        ok=matches and hits==set(entries)
        if not skip:
            assert ok,(set(entries)-hits,result.stdout[-900:],len(answers),len(expected))
        else:
            assert not ok and skip not in hits,skip
        return matches
    trial('')
    trace_only=[entry for entry in entries if trial(entry)]
    print('adapter bypasses refused',len(entries),'trace only',trace_only,flush=True)
    assert not trace_only, 'bypass survived output comparison: '+str(trace_only)
    return dict(compiled_vectors=len(compiled),build=' '.join(command),test='--exact sites_vectors::harvest_sites --nocapture',
                calls=entries,bypasses_refused=len(entries),trace_only=trace_only)

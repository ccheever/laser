"""Build the scratch adapter once with independent per-entry skip controls."""
import os, subprocess, json
from pathlib import Path
from workspace import pkg, write, capture

def controls(tree,work,run,stage):
    bindings=tree/pkg/'inspect-k/lib.rs'
    code=bindings.read_text()
    entries=['cli_loc_table','cli_loc_rank','ce_compiled_new','ce_inspect_directory','ce_canonical','ce_inspect_plan_options','ce_place_fmt','ce_declared','ce_compiled_mapped',
             'ce_compiled','ce_screen','ce_walk','ce_inspect_step','ce_plain_mounts','ce_detail','ce_inspect_assign','ce_inspect_drop',
             'ce_inspect_patch','ce_inspect_last','ce_inspect_file_add','ce_inspect_file_get','ce_inspect_revision_error','ce_inspect_exclusion','obs_encode','obs_schema','ce_inspect_roots','ce_inspect_handler']
    negative=code
    for name in entries:
        start=negative.index('{',negative.index('pub fn '+name+'('))+1
        skip='\n    if std::env::var("CE_INSPECT_SKIP").as_deref()==Ok("'+name+'"){return Err(LaserError::Fail(9091))}\n'
        negative=negative[:start]+skip+negative[start:]
    write(bindings,negative)
    def challenge(*cmd,cwd):
        log=run(*cmd[:cmd.index('--')],'--no-run','--message-format=json',cwd=cwd)
        messages=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
        binary,=[x['executable'] for x in messages if x.get('executable') and x['target']['name']=='inspect_capture']
        stage['bypass_refused']=[]
        for name in entries:
            p=subprocess.run([binary,'--test-threads=1'],cwd=tree/pkg,env=dict(os.environ,CE_INSPECT_SKIP=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            assert p.returncode and 'Fail(9091)' in p.stdout,(name,p.stdout[-1000:])
            stage['bypass_refused'].append(name)
        (work/'trace.tsv').unlink(missing_ok=True)
        (work/'ownership.tsv').unlink(missing_ok=True)
        return run(binary,'--test-threads=1',cwd=tree/pkg)
    try:
        assert capture(tree,work,challenge)==Path("oracle/capture.tsv").read_text()
        assert (work/'ownership.tsv').read_text()==Path('oracle/ownership.tsv').read_text()
    finally:
        write(bindings,code)

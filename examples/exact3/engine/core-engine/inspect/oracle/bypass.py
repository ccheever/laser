"""Build the scratch adapter once with independent per-entry skip controls."""
import os, subprocess, json, canary
from pathlib import Path
from workspace import pkg, write, capture

def controls(tree,work,run,stage):
    bindings=tree/pkg/'inspect-k/lib.rs'
    code=bindings.read_text()
    entries=['cli_loc_table','cli_loc_rank','ce_compiled_new','ce_inspect_directory',*canary.edits,'ce_place_fmt','ce_declared','ce_compiled_mapped',
             'ce_compiled','ce_screen','ce_inspect_projection','ce_inspect_directory_loan','ce_inspect_tokens','ce_inspect_site',
             'ce_shell_new','ce_shell_open','ce_shell_retire','ce_shell_detach','ce_shell_exchange_closed','ce_inspect_step','ce_plain_mounts','ce_detail','ce_inspect_assign','ce_inspect_drop',
             'ce_inspect_patch','ce_inspect_turn','ce_inspect_file_add','ce_inspect_file_get','ce_inspect_revision_error','ce_inspect_exclusion','obs_encode','obs_schema','ce_inspect_roots','ce_inspect_handler']
    # Keep the ABI success status and replace a real result. These controls
    # must change a visible assertion in the application or retirement probe.
    replacements=['ce_inspect_turn','ce_inspect_projection','ce_inspect_directory_loan','ce_inspect_exclusion']
    negative=canary.instrument(code)
    for name in entries:
        start=negative.index('{',negative.index('pub fn '+name+'('))+1
        skip='\n    if std::env::var("CE_INSPECT_SKIP").as_deref()==Ok("'+name+'"){return Err(LaserError::Fail(9091))}\n'
        negative=negative[:start]+skip+negative[start:]
    for name in replacements:
        start=negative.index('pub fn '+name+'(')
        pos=negative.index('    Ok(out_ret)',start,negative.index('\n}',start))
        change='    if std::env::var("CE_INSPECT_REPLACE").as_deref()==Ok("'+name+'"){return Ok(Default::default())}\n'
        negative=negative[:pos]+change+negative[pos:]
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
        stage['replacement_refused']=[]
        for name in replacements:
            p=subprocess.run([binary,'--test-threads=1'],cwd=tree/pkg,env=dict(os.environ,CE_INSPECT_REPLACE=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            assert p.returncode and 'panicked at' in p.stdout and 'Fail(9091)' not in p.stdout,(name,p.stdout[-1000:])
            stage['replacement_refused'].append(name)
        stage['altered_images']=[]
        for name in canary.edits:
            (work/'trace.tsv').unlink(missing_ok=True)
            (work/'ownership.tsv').unlink(missing_ok=True)
            p=subprocess.run([binary,'--test-threads=1'],cwd=tree/pkg,env=dict(os.environ,CE_INSPECT_ALTER=name),
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            # An adapter that returned Rust's own answer would pass with an
            # unchanged capture. K's altered answer must show: either a changed
            # canonical result, or a panic where a K guard refuses it.
            if p.returncode:
                assert 'panicked at' in p.stdout and 'Fail(9091)' not in p.stdout,(name,p.stdout[-1200:])
                stage['altered_images'].append([name,'panicked'])
                continue
            original=Path('oracle/capture.tsv').read_text().splitlines()
            actual=(work/'trace.tsv').read_text().splitlines()
            assert len(actual)==len(original)
            # Columns 3 to 7 are the image, tags, events, work items and length.
            changed=sum(a.split('\t')[3:]!=b.split('\t')[3:] for a,b in zip(actual,original)
                        if len(a.split('\t'))==len(b.split('\t'))==8)
            assert changed>0,(name,'no canonical result changed')
            stage['altered_images'].append([name,changed])
        (work/'trace.tsv').unlink(missing_ok=True)
        (work/'ownership.tsv').unlink(missing_ok=True)
        return run(binary,'--test-threads=1',cwd=tree/pkg)
    try:
        assert capture(tree,work,challenge)==Path("oracle/capture.tsv").read_text()
        assert (work/'ownership.tsv').read_text()==Path('oracle/ownership.tsv').read_text()
    finally:
        write(bindings,code)

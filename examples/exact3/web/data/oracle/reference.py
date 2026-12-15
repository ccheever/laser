"""Recheck the failing integration inputs against the untouched Rust crate."""
import json,os,shlex,subprocess,sys
from pathlib import Path
from harvest import prepare

def run_reference(work,rust):
    tree=prepare(work/'stock',rust)
    # Different trees can share one Cargo target. Force the reference build script to run.
    (tree/"web/build.rs").touch()
    env=dict(os.environ,TMPDIR=str(work),RUST_TEST_THREADS='1',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    offline=['python3','-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    cmd=offline+['cargo','test','--locked','--offline','--no-fail-fast','-p','exact-static-web',
        '--test','authored_data','--','snapshot_constant_data_preserves_delivery','every_browser_fixture_script_parses_without_a_browser']
    file=work/'reference-authored.log'
    with file.open('w') as log:
        p=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
    def clean(s):
        return s.replace(str(Path('..').resolve()),'$WEB').replace(str(work),'$TMPDIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(env['HOME'],'$HOME')
    text=clean(file.read_text())
    result={'command':clean(shlex.join(cmd)),'exit':p.returncode}
    if p.returncode:
        result['output']='oracle/failures/reference-authored.txt'
        Path(result['output']).write_text(text)
    if (work/'authored-data.log').exists():
        def hashes(s):return [l for l in s.splitlines() if l.startswith('  left: ')]
        result['same_observed_snapshot']=bool(hashes(text)) and hashes(text)==hashes((work/'authored-data.log').read_text())
    (work/'reference.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result,flush=True)
    return result

if __name__=='__main__':
    run_reference(Path(os.environ['CARGO_TARGET_DIR'])/'webdata',Path(os.environ['RUST_TREE']))

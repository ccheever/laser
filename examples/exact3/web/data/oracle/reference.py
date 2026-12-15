"""Recheck the failing integration inputs against the untouched Rust crate."""
import json,os,re,shlex,subprocess,sys
from pathlib import Path
from harvest import prepare

def run_reference(work,rust):
    tree=prepare(work/'stock',rust)
    # Different trees can share one Cargo target. Force the reference build script to run.
    (tree/"web/build.rs").touch()
    env=dict(os.environ,TMPDIR=str(work),RUST_TEST_THREADS='1',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    offline=['python3','-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    def clean(s):
        return s.replace(str(Path('..').resolve()),'$WEB').replace(str(work),'$TMPDIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(env['HOME'],'$HOME')
    def run(label,*args):
        cmd=offline+['cargo','test','--locked','--offline','--no-fail-fast','-p','exact-static-web',*args]
        file=work/(label+'.log')
        with file.open('w') as log:
            p=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
        text=clean(file.read_text(errors='replace'))
        info={'command':clean(shlex.join(cmd)),'exit':p.returncode}
        summaries=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
        if summaries:
            info.update(zip(('passed','failed','ignored'),map(int,summaries[-1])))
        if p.returncode:
            info['output']='oracle/failures/'+label+'.txt'
            err=re.sub(r'(?m)^ +(?:Compiling |Blocking waiting )[^\n]*\n','',text)
            Path(info['output']).write_text('\n'.join(line.rstrip() for line in err.splitlines())+'\n')
        return info,text
    result,text=run('reference-authored','--test','authored_data','--',
        'snapshot_constant_data_preserves_delivery','every_browser_fixture_script_parses_without_a_browser')
    if (work/'authored-data.log').exists():
        def hashes(s):return [l for l in s.splitlines() if l.startswith('  left: ')]
        result['same_observed_snapshot']=bool(hashes(text)) and hashes(text)==hashes((work/'authored-data.log').read_text())
    result['app-data'],text=run('reference','--lib','--','app_data::')
    if (work/'app-data.log').exists():
        def missing(s):return [l for l in clean(s).splitlines() if 'missing bin/esbuild' in l]
        result['app-data']['same_esbuild_error']=bool(missing(text)) and missing(text)==missing((work/'app-data.log').read_text())
    (work/'reference.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result,flush=True)
    return result

if __name__=='__main__':
    run_reference(Path(os.environ['CARGO_TARGET_DIR'])/'webdata',Path(os.environ['RUST_TREE']))

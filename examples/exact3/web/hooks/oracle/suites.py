from pathlib import Path
import re, os, json, subprocess, shutil, tempfile, sys
work=Path(os.environ['TMPDIR'])
rust=Path(os.environ['RUST_TREE'])
tree=work/'tree'
web=tree/'web'
src=web/'src'
def checkout():
    if not (tree/'.hooks-pin').exists() or (tree/'.hooks-pin').read_text()!=os.environ['EXACT3_PIN']:
        dest=Path(tempfile.mkdtemp(dir=work))
        shutil.copytree(rust,dest,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('target','.git'))
        (dest/'.hooks-pin').write_text(os.environ['EXACT3_PIN'])
        if tree.exists(): tree.rename(dest.with_name(dest.name+'-old'))
        dest.rename(tree)
    for name in ['src/lib.rs','src/regions.rs','src/control.rs','src/control/emission.rs','build.rs']:
        shutil.copyfile(rust/'web'/name,web/name)
    for test in [*list((rust/'web/tests').rglob('*.rs')),rust/'web/src/control_hooks_tests.rs']:
        assert test.read_bytes()==(tree/test.relative_to(rust)).read_bytes()
    (tree/'target').mkdir(exist_ok=True)

def runtime():
    host=subprocess.check_output(['rustc','-vV'],text=True).split('host: ')[1].splitlines()[0]
    runner='CARGO_TARGET_'+host.replace('-','_').upper()+'_RUNNER'
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2',HOOK_LIB=str(work),
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    env[runner]=str(Path('../controls/oracle/runner.sh').resolve())
    return env

def suite(label, flags, env, package='exact-static-web'):
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*flags.split()]
    print(label,flush=True)
    log=work/(label+'.log')
    with log.open('w') as output:
        proc=subprocess.run(args,env=env,cwd=tree,stdout=output,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    stats=dict(command=' '.join(args),exit=proc.returncode,passed=sum(int(a) for a,b,c in counts),
               failed=sum(int(b) for a,b,c in counts),ignored=sum(int(c) for a,b,c in counts))
    if proc.returncode:
        print(text[-900:],flush=True)
        stats['failures']=[x for x in text.splitlines() if x.endswith(' ... FAILED') or x.startswith('error:')][:50]
    if label.endswith('-web'):
        from cargo_results import update
        update(stats,text)
    print(stats,flush=True)
    (work/(label+'.json')).write_text(json.dumps(stats,indent=2))
    return stats

def assigned(label,env):
    temp=Path(tempfile.mkdtemp(dir=work,prefix=label))
    data=temp/'fixtures.json'
    subprocess.run(['node','oracle/fixtures.mjs',data],check=True)
    (temp/'publication-refusals.json').write_text('[]')
    env.update(EXACT_CONTROL_DIFFERENTIAL_DIR=str(temp),EXACT_FORM_CASES=str(temp/'form.json'),
               EXACT_ROUTE_LOADING_BUILD=json.dumps([str(tree/'apps/web-fixture/form'),str(temp/'out'),False,False]))
    out={}
    for name,args in [('hooks','--lib control::tests:: -- --include-ignored'),
                      ('submit','--test root-submit'),('form','--test form -- --include-ignored --skip form_uses_the_runner_answers_in_chromium'),
                      ('exchange','--test control_differential -- --ignored --nocapture')]:
        out[name]=suite(label+'-'+name,args,env)
        if out[name]['exit'] and not out[name]['failed']: break
    out['fixtures']=len(json.loads(data.read_text()))
    out['refused']=len(json.loads((temp/'publication-refusals.json').read_text()))
    (work/(label+'.path')).write_text(str(temp))
    return out

if __name__=='__main__':
    checkout()
    env=runtime()
    label=sys.argv[1]
    if label!='stock':
        from adapter.install import install
        install(work,src,rust)
        calls=work/(label+'.calls')
        calls.write_text('')
        env['HOOK_CALLS']=str(calls)
    result=assigned(label,env)
    (work/(label+'.json')).write_text(json.dumps(result,indent=2))

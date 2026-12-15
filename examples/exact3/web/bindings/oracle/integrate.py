"""Run the unchanged web and dependent suites, keeping all diagnostics."""
from pathlib import Path
import os,re,json,shlex,shutil,subprocess,sys
from stage import rust,tree,work
from adapter.install import install

def clean(s):
    for key in ('TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME'):
        if os.getenv(key): s=s.replace(os.environ[key],'$'+key)
    return s

def integration(stage):
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    build=work/'integration'
    build.mkdir(exist_ok=True)
    for file in ['webbindings.rs','libwebbindings.a']:
        shutil.copyfile(work/file,build/file)
    cmd=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_bindings_adapter',
         '-L','native='+str(build),'-l','static=webbindings','oracle/adapter/lib.rs',
         '-o',str(build/'libweb_bindings_adapter.rlib')]
    stage['commands'].append(clean(shlex.join(cmd)))
    subprocess.run(cmd,env=dict(os.environ,BINDINGS=str(build/'webbindings.rs')),check=True)
    saved=['build.rs','src/lib.rs','src/bindings.rs','src/binding-styles.rs','src/binding-members.rs',
           'src/binding-constants.rs','src/binding-stops.rs','src/binding_elide.rs']
    env=dict(os.environ,WEB_LIB_DIR=str(build),CARGO_TARGET_DIR=str(work/'test'),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    runner=['sandbox-exec','-p','(version 1)(allow default)(deny network*)'] if sys.platform=='darwin' else [sys.executable,'-B','../oracle/offline.py']
    try:
        install(tree,rust)
        for package in ['exact-static-web','exact-web-routes-check']:
            cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',package]
            stage['commands'].append(clean(shlex.join(cmd)))
            print('Testing',package,flush=True)
            log=work/(package+'.log')
            with log.open('w') as f:
                code=subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
            text=log.read_text()
            parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text)[1:]
            counts=[0,0,0]
            for part in parts:
                matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
                if matches: counts=[x+int(y) for x,y in zip(counts,matches[-1])]
            stage[package]=dict(exit=code,passed=counts[0],failed=counts[1],ignored=counts[2])
            print(stage[package],flush=True)
            if code or not counts[0]:
                diagnostics=''.join(part for part in parts if 'test result: FAILED' in part)
                file=Path('oracle')/(package+'.txt')
                file.write_text(clean(diagnostics or text[-12000:]))
                stage[package]['output']=str(file)
    finally:
        for file in saved: shutil.copyfile(rust/'web'/file,tree/'web'/file)
    stage['complete']=all(stage[p]['exit']==0 and stage[p]['passed'] for p in ['exact-static-web','exact-web-routes-check'])
    return stage['complete']

if __name__=='__main__':
    stage={'commands':[],'complete':False}
    try:
        if not integration(stage): sys.exit(1)
    finally:
        Path('integration.json').write_text(json.dumps(stage,indent=2)+'\n')

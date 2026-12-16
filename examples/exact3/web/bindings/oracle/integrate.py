"""Run the unchanged web and dependent suites, keeping all diagnostics."""
from pathlib import Path
import os,re,json,shlex,shutil,subprocess,sys
from stage import rust,tree,work
from adapter.install import install

from control import environment,diagnostics,clean,save,matrix_pair
import hashlib

def build_adapter(stage):
    build=work/'integration'
    build.mkdir(exist_ok=True)
    for file in ['webbindings.rs','libwebbindings.a']:
        shutil.copyfile(work/file,build/file)
    cmd=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_bindings_adapter',
         '-L','native='+str(build),'-l','static=webbindings','oracle/adapter/lib.rs',
         '-o',str(build/'libweb_bindings_adapter.rlib')]
    stage['commands'].append(clean(shlex.join(cmd)))
    subprocess.run(cmd,env=dict(os.environ,BINDINGS=str(build/'webbindings.rs')),check=True)
    return build

def integration(stage,focused=False):
    stage['scope']='focused' if focused else 'full'
    stage['sha256']=hashlib.sha256((work/'webbindings.lsrk').read_bytes()).hexdigest()
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # The route package writes its two history ledgers relative to the workspace.
    (tree/'target').mkdir(exist_ok=True)
    build=build_adapter(stage)
    saved=['build.rs','src/lib.rs','src/expr.rs','src/bindings.rs','src/binding-styles.rs','src/binding-members.rs',
           'src/binding-constants.rs','src/binding-stops.rs','src/binding_elide.rs']
    env,runner=environment()
    env['WEB_LIB_DIR']=str(build)
    try:
        install(tree,rust)
        for package in ['exact-static-web','exact-web-routes-check']:
            cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',package]
            if focused and package=='exact-static-web':
                cmd+=['--lib','--test','root_height','--test','dimensions']
            stage['commands'].append(clean(shlex.join(cmd)))
            print('Testing',package,flush=True)
            log=work/(package+'.log')
            with log.open('w') as f:
                code=subprocess.run(cmd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
            text=log.read_text()
            counts,detail=diagnostics(package,text)
            stage[package]=dict(exit=code,passed=counts[0],failed=counts[1],ignored=counts[2])
            print(stage[package],flush=True)
            if code or not counts[0]:
                stage[package]['output']=save(('focused-' if focused else '')+package,detail)
        if not focused: stage['isolated_pair']=matrix_pair(env,runner)
    finally:
        for file in saved: shutil.copyfile(rust/'web'/file,tree/'web'/file)
    stage['complete']=not focused and stage['isolated_pair']['passed']==100 and stage['isolated_pair']['exit']==0 and all(stage[p]['exit']==0 and stage[p]['passed'] for p in ['exact-static-web','exact-web-routes-check'])
    return stage['complete']

if __name__=='__main__':
    stage={'commands':[],'complete':False}
    focused='focused' in sys.argv
    try:
        integration(stage,focused)
        if not stage['complete']: sys.exit(1)
    finally:
        Path('focused.json' if focused else 'integration.json').write_text(json.dumps(stage,indent=2)+'\n')


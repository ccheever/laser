import os, sys, re, shutil, subprocess, json, shlex
from pathlib import Path
from stage import prepare

sys.path.insert(0,str(Path("../oracle").resolve()))
from integration import totals, diagnostics

def integrate(work,run,stage,clean,short=False):
    tree=prepare(work,'linked')
    src=tree/'web/src'
    orig=Path(os.environ['RUST_TREE'])/'web/src'
    adapter=Path('oracle/adapter')
    for name in ['clock.rs','wall_time.rs','turn_work.rs']:
        text=(adapter/name).read_text()
        original=(orig/name).read_text()
        if name=='clock.rs':
            text+='\n#[cfg(test)]\n'+original[original.index('const HOOKS'):original.index('const START')]
            text+=original[original.index('#[cfg(test)]'):]
        if name=='turn_work.rs':
            tests=re.findall(r'(?ms)^#\[test\]\n.*?^\}\n',original)
            assert len(tests)==original.count('#[test]')
            text+='\n'.join(tests)
        (src/name).write_text(text)
    shutil.copyfile(adapter/'common.rs',src/'timer_common.rs')
    with (src/'lib.rs').open('a') as lib:
        lib.write('extern crate timer_k;\nmod timer_common;\n')
    archive=work/'libtimer_k.rlib'
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','timer_k',
        '-L','native='+str(work),'-l','static=timers',work/'timers.rs','-o',archive)
    build=tree/'web/build.rs'
    build.write_text((orig.parent/'build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("TIMER_LIB"));
    println!("cargo:rerun-if-changed={}/libtimer_k.rlib",env!("TIMER_LIB"));'''))
    env=dict(os.environ,RUSTC_WRAPPER=str(Path('oracle/link.py').resolve()),TIMER_LIB=str(work),CARGO_NET_OFFLINE='true',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    stage['sockets_disabled']=bool(runner)
    suites=[('assigned','exact-static-web',['--test','clock','--test','root-repeat'])]
    if not short:
        suites+=[('exact-session-web','exact-session-web',[]),('exact-static-web','exact-static-web',[])]
    for key,package,extra in suites:
        cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p',package]+extra
        label=clean(shlex.join(cmd))
        stage['commands'].append(label)
        print(label,flush=True)
        log=work/(key+'.log')
        with log.open('w') as out:
            p=subprocess.run(cmd,env=env,stdout=out,stderr=subprocess.STDOUT)
        text=log.read_text()
        entry=stage[key]=dict(totals(text),exit=p.returncode)
        if p.returncode:
            entry['output']=diagnostics(key,text,clean)
            print(clean(text[-1200:]),flush=True)
        print(key,entry,flush=True)
        (work/'integrated.json').write_text(json.dumps(stage,indent=2))
        if not entry.get('passed'): stage.setdefault('blocked',[]).append(key)

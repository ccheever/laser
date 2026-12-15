import os, sys, re, shutil, subprocess, json, shlex
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from stage import prepare

sys.path.insert(0,str(Path("../oracle").resolve()))
from integration import totals, diagnostics

def integrate(work,run,stage,clean,short=False):
    tree=prepare(work,'linked')
    (tree/"target").mkdir(exist_ok=True)  # Report files written by routes fixtures.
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
    env['RUSTDOCFLAGS']=env.get('RUSTDOCFLAGS','')+' -L '+str(work)
    runner=[sys.executable,'-B','../oracle/offline.py'] if sys.platform.startswith('linux') else []
    stage['sockets_disabled']=bool(runner)
    manifest=str(tree/'Cargo.toml')
    web='exact-static-web'
    dependent='exact-web-routes-check'
    suites=[('assigned',web,[['--test','clock','--test','root-repeat']])]
    if not short:
        # Avoid retaining every linked test binary on a shared disk.
        meta=json.loads(run('cargo','metadata','--offline','--locked','--no-deps',
                            '--format-version=1','--manifest-path',manifest))
        pkg=next(p for p in meta['packages'] if p['name']==web)
        targets=[t for t in pkg['targets'] if t['test']]
        assert all(t['kind'] in (['lib'],['test']) for t in targets)
        tests=sorted(t['name'] for t in targets if t['kind']==['test'])
        assert {'clock','root-repeat'}<=set(tests)
        stage['web_integration_targets']=len(tests)
        # The matrix publishes thousands of independent fixtures. Run it in
        # its own scratch log while Cargo processes the other test binaries.
        tests.remove('mechanism_matrix')
        groups=[['--lib']]
        for i in range(0,len(tests),6):
            groups.append([arg for name in tests[i:i+6] for arg in ('--test',name)])
        groups.append(['--doc'])
        suites+=[(dependent,dependent,[[]]),(web,web,groups)]
    def command(package,extra):
        cmd=runner+['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',manifest,'-p',package]+extra
        label=clean(shlex.join(cmd))
        stage['commands'].append(label)
        print(label,flush=True)
        return cmd

    def execute(cmd,log):
        with log.open('ab') as out:
            pos=out.tell()
            p=subprocess.run(cmd,env=env,stdout=out,stderr=subprocess.STDOUT)
        with log.open('rb') as src:
            src.seek(pos)
            return p.returncode,src.read().decode()

    def prune(batch):
        if os.environ.get('TIMER_PRUNE')!='1': return
        for exe in re.findall(r'(?m)^ +Running [^\n]+\.rs \(([^\n]+)\)$',batch):
            path=Path(exe).resolve()
            if (work.parent/'debug') in path.parents and re.search(r'-[0-9a-f]{16}$',path.name):
                path.unlink(missing_ok=True)

    with ThreadPoolExecutor(max_workers=1) as pool:
        matrix=None
        for key,package,batches in suites:
            if key==dependent:
                matrix_log=work/'mechanism_matrix.log'
                matrix_log.write_text('')
                cmd=command(web,['--test','mechanism_matrix'])
                matrix=pool.submit(execute,cmd,matrix_log)
            log=work/(key+'.log')
            log.write_text('')
            code=0
            for extra in batches:
                rc,batch=execute(command(package,extra),log)
                code=code or rc
                print(key,totals(batch),rc,flush=True)
                if key==web and extra[0]=='--test': prune(batch)
            if key==web and matrix is not None:
                rc,batch=matrix.result()
                code=code or rc
                with log.open('a') as out:
                    out.write('\n'+batch)
                prune(batch)
            text=log.read_text()
            entry=stage[key]=dict(totals(text),exit=code)
            if code:
                entry['output']=diagnostics(key,text,clean)
            print(key,entry,flush=True)
            (work/'integrated.json').write_text(json.dumps(stage,indent=2))
            if not code and not entry.get('passed'):
                raise RuntimeError(f'No passing tests recorded for {key}')

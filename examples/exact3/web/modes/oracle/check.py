import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
evidence = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
commands = []

def run(*args, reject=False, **kw):
    cmd = ' '.join(map(str,args)).replace(str(work),'$TMPDIR').replace(laser,'$LASER')
    if env.get('RUST_TREE'):
        cmd = cmd.replace(env['RUST_TREE'],'$RUST_TREE')
    commands.append(cmd)
    print(cmd[:160],flush=True)
    res = subprocess.run(args, text=True, capture_output=True, **kw)
    if bool(res.returncode) != reject:
        raise RuntimeError(res.stdout[-1800:]+res.stderr[-3000:])
    return res.stdout

def harvest():
    root = Path(env['RUST_TREE'])/'web'
    def body(file, name):
        src = (root/'src'/file).read_text()
        at = src.index('fn '+name+'(')
        return ('pub ' if name=='escape' else '')+src[at:src.index('\n}',at)+2]+'\n'
    (work/'reference.rs').write_text('mod projection {\n'+body('projection.rs','escape')+'}\n'
                                     +body('window_mode.rs','attribute')+body('mode.rs','paint')
                                     +body('events.rs','replace_once').replace('fn replace_once','fn hook')
                                     +body('window_mode.rs','select')+body('window_mode.rs','turn'))
    facts=Path('oracle/adapter/facts.rs').read_text()
    (work/'axis_reference.rs').write_text(facts[facts.index('fn axes('):facts.index('pub fn effects(')]
        +body('mode.rs','words')+body('mode.rs','boundary_ink'))
    shutil.copy('oracle/axis_edges.rs',work)
    shutil.copy(root/'tests/mode_pins.rs',work)
    shutil.copy('oracle/harvest.rs',work)
    run('rustc','--edition=2021',work/'harvest.rs','-o',work/'harvest')
    raw = ''.join(sorted(set(run(work/'harvest').splitlines(keepends=True))))
    path = Path('oracle/vectors.tsv')
    if mode=='harvest': path.write_text(raw)
    assert path.read_text()==raw

from stage import join
from replay import replay, captured

def main():
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path,work)
    shutil.copy('../types.lsrk',work)
    src = (work/'webmodes.lsrk')
    src.write_text(join())
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src.read_text(),re.M)
    assert len(names)==len(set(names)), 'duplicate declaration in the joined K'
    evidence['joined_names']=len(names)
    evidence['rung1'] = {'commands':commands}
    for target in ['native64','wasm32']:
        flags = ['--static-lib',work/'libwebmodes.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'modes.wasm']
        log = run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        evidence['rung1'][target]=dict(approved=a,residual=t-a)
    evidence['rung1']['commands']=commands.copy()
    commands.clear()
    from stage import closure
    assert Path('vendor/modes_join.lsrk').read_text()==closure()
    for src_num in Path('vendor/num').glob('num_*.lsrk'):
        assert src_num.read_bytes()==(Path('../../num')/src_num.name[4:]).read_bytes(), src_num
    for name in ['types.lsrk','bridge.lsrk']:
        assert (Path('vendor/plan')/name).read_bytes()==(Path('../../plan/kernel-helpers')/name).read_bytes(), name
    if mode not in ('k','dev'):
        evidence['rustc']=run('rustc','--version').strip()
        run('rustc','--edition=2021','oracle/debug_data.rs','-o',work/'debug_table')
        assert run(work/'debug_table')==Path('vendor/style/debug_data.lsrk').read_text()
        evidence['debug_table']='all non-ASCII Unicode scalar values matched rustc'
        harvest()
        from measure import bench,driver
        if mode=='bench':
            return bench(run,work)
    if mode=='harvest':
        from integrate import install,suite
        install(True)
        for label,args in suites:
            suite(label,args)
        assert suite('stock-api',api_args)==0
        Path('oracle/census.tsv').write_text(shape_rows('stock-api')[1])
        from extra import probes
        Path('oracle/probes.tsv').write_text(probes())
        Path('oracle/fixtures.tsv').write_text(captured(work))
        return
    files=['oracle/'+name+'.tsv' for name in ['vectors','fixtures','probes','census']]
    vectors={file:Path(file).read_text().splitlines() for file in files}
    rows=sum(vectors.values(),[])
    cases=work/'cases.lsrk'
    private=Path('oracle/private.lsrk').read_text()
    program=replay(src.read_text(),rows)+'\n'+private
    cases.write_text(program)
    sdk=dict(env)
    if env.get('MODES_SDK'): sdk['SDKROOT']=env['MODES_SDK']
    result=json.loads(run(laser,'test',cases,'--json','--pilot-fuel','100000000',env=sdk))
    print(result,flush=True)
    assert result['ok'] and result['passed']==len(rows)+private.count('pub fn test_web_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    wasm=json.loads(run('node','oracle/wasm.mjs',work/'modes.wasm',*files))
    evidence['rung2']=dict(commands=commands,passed=result['passed'],arms=result['arms'],
        vectors={file:len(v) for file,v in vectors.items()},private_tests=result['passed']-len(rows),wasm=wasm)
    if mode=='dev': return
    from seeds import seeds
    evidence['rung2']['script_faults']=seeds(work)
    if mode=='k':
        print(evidence)
        return
    evidence['rung2']['generated']=driver(run,work,True)
    from results import integration,audit,packages
    status=0
    if mode=='check':
        from integrate import install,suite,tree
        from extra import probes
        from packages import prepare,run_package
        # Always take the supplied source tree for a fresh integrated run.
        if tree.exists(): shutil.rmtree(tree)
        audit_job=subprocess.Popen([sys.executable,'-B','oracle/audit.py'])
        install(True)
        for label,args in suites: status|=suite(label,args)
        status|=suite('stock-api',api_args)
        raw=probes()
        (work/'probes.tsv').write_text(raw)
        install(False)
        status|=suite('linked-api',api_args)
        install(False,entries=False)
        for label,args in suites:
            status|=suite({'capture':'linked','census':'linked-census'}[label],args)
        prepare()
        for package in packages: status|=run_package(package)
        assert audit_job.wait()==0
    report=integration()
    report['capture_equal']=captured(work)==Path(files[1]).read_text()
    report['probes_equal']=(work/'probes.tsv').read_text()==Path(files[2]).read_text()
    report['fresh_run']=mode=='check'
    from results import counts
    report['probe_cases']=counts('probes')['passed']
    api_names=sorted(re.findall(r'pub\(crate\) fn (\w+)',Path('oracle/adapter/lib.rs').read_text()))
    observed=(work/'linked-api/answers').read_text()
    asserted=sorted(line.split('\t',1)[0] for line in observed.splitlines())
    skipped=sorted(re.findall(r'skip refused (\w+)',(work/'linked-api.log').read_text()))
    incidental=sorted(re.findall(r'incidental refused (\w+)',(work/'linked-api.log').read_text()))
    api=dict(entries=len(asserted),refused=len(skipped),incidental_refused=len(incidental),answers_equal=observed==(work/'stock-api/answers').read_text(),
             all_exercised=api_names==asserted==skipped==incidental,command='cargo test --offline --locked --no-fail-fast -p exact-static-web '+' '.join(api_args))
    report['adapter']=api
    stock,unique=shape_rows('stock-api')
    linked,_=shape_rows('linked-api')
    shape=dict(plans=sum(row.startswith('kh_tuples\t') for row in stock),
        requests=sum(row.startswith('web_mode_read\t') for row in stock),
        stock_equal=linked==stock, vectors_equal=unique==Path(files[3]).read_text())
    report['shape_replay']=shape
    if not all(shape.values()): status|=1
    if not api['all_exercised'] or not api['answers_equal']: status|=1
    if mode=='report':
        report['scope']='Reused Cargo logs. See research.md.'
    evidence['rung2']['commands'].append('python3 -B oracle/seeds.py')
    evidence['rung2']['mutation']=audit()
    evidence['rung3']=report
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(json.dumps(report,indent=2))
    failed=any(s.get('failed') or s.get('incomplete') for s in report['suites'].values())
    different=any(report[key]['after_temp_normalization'] or report[key]['different_cases'] for key in ('pins','census'))
    if status or failed or different or not report['capture_equal'] or not report['probes_equal']:
        raise SystemExit('Integration or capture failed. See evidence.json and oracle/failures.')

def shape_rows(label):
    rows=sorted((work/label/'shape.tsv').read_text().splitlines())
    return rows,''.join(row+'\n' for row in sorted(set(rows)))

api_args=['--lib','--','mode_entries::','mode_shape::mode_binding_shape_census','--nocapture','--test-threads=1']
suites=[('capture',['--test','mode_pins','--','--include-ignored','--test-threads=1']),
        ('census',['--lib','mode_census_tests','--','--nocapture'])]
if __name__=='__main__':
    if mode not in ['check','k','dev','bench','report','harvest']:
        raise SystemExit('usage: ./check.sh [check|k|dev|bench|report|harvest]')
    main()

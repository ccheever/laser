import hashlib,json,os,platform,re,shlex,subprocess,sys
from pathlib import Path
from join import join,write_graph
from minimum import bind,expected
root=Path.cwd()
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game'
laser=os.environ['LASER']
e=dict(rust=os.environ['EXACT3_PIN'],laser=os.environ['K_PIN'],host=platform.platform(),commands=[])
def run(*args,cwd=s,negative=False,env=None):
    if args[0]=='rustc' and '--test' in args:args=(*args,'--error-format=short')
    cmd=shlex.join(list(map(str,args)))
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True,env=env)
    if args[0]=="cargo" and args[1]=="test":(s/(args[6]+".err")).write_text(p.stderr)
    for path,token in [(laser,'$LASER'),(str(s),'$S'),(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),(str(game),'$RUST_TREE/game'),(str(root),'$PWD')]:
        cmd=cmd.replace(path,token)
    e['commands'].append([cmd,p.returncode])
    if negative and p.returncode and not p.stdout:print(p.stderr[-1600:])
    if p.returncode and not negative:
        (s/'error.log').write_text(p.stderr)
        print(cmd,p.stdout[-1800:],p.stderr[-1800:])
        raise SystemExit(p.returncode)
    return p.stdout

def rust():
    output=run('cargo','build','--offline','--locked','--release','-p','exact-game-physics-2d','--message-format=json',cwd=game)
    deps={}
    for line in output.splitlines():
        item=json.loads(line)
        for file in item.get('filenames',[]):
            if file.endswith(('.rlib','.so','.dylib')):
                deps[item['target']['name']]=Path(file)
    flags=['rustc','--edition=2021','-O','-Coverflow-checks=yes']
    for folder in sorted(set(p.parent for p in deps.values())):
        flags+=['-L','dependency='+str(folder)]
    for name,path in deps.items():
        if name.startswith('exact_game_') or name=='libm':
            flags+=['--extern',f'{name}={path}']
    return flags

def harvest(plan=False):
    tests=game/'physics/2d/tests'
    squares=re.findall(r'points\(&\[(.*?)\]\)',(tests/'topology.rs').read_text(),re.S)
    huge=re.findall(r'Vec2::new\((.*?), (.*?)\)',(tests/'durable_save.rs').read_text().split('let huge_poly =')[1].split('];')[0])
    assert len(squares)==2 and len(huge)==3
    fixtures=''.join(f'validate({str(bool(i)).lower()},&[{v}]);' for i,v in enumerate(squares))
    fixtures+='validate(false,&['+','.join(f'[{x},{y}]' for x,y in huge)+']);'
    (s/'fixtures.rs').write_text('{'+fixtures+'}')
    flags=rust()
    run(*flags,root/'oracle/vectors.rs','-o','vectors')
    from overlay import copy_source,add
    src=copy_source("private")
    private=Path("oracle/private.rs").read_text()
    path=src/'lib.rs'
    code=path.read_text().replace('mod body;',private[:private.index('fn main()')]+'\nmod body;')
    path.write_text(code+'\n'+private[private.index('fn main()'):].rstrip()[:-1]+'solver::probe_rows();solver::probe_limits();geometry::probe_geometry();geometry::probe_hulls();broadphase::probe_bounds();probes();ccd::probe_ccd();\n}\n')
    from fragments import phases,search
    add(src/'lib.rs',phases(src))
    add(src/"ccd.rs",search(src))
    add(src/"solver/lanes.rs",Path("oracle/lanes.rs").read_text())
    add(src/"solver/lanes.rs",Path("oracle/batch.rs").read_text())
    add(src/"solver.rs","pub(super) fn probe_groups(g:bool){lanes::probe_batches(g)}")
    add(src/'solver.rs',Path("oracle/solver.rs").read_text())
    add(src/'solver.rs',Path("oracle/row_audit.rs").read_text())
    # The sleep phase is inline. Exercise its exact source in a private
    # method so the oracle can set the intermediate velocities and roots.
    solver=(src/'solver.rs').read_text()
    start=solver.index("        let minimum = &mut self.minimum;")
    end=solver.index("        profile_end!(sleep,",start)
    add(src/'solver.rs',"""impl SolverScratch {
        fn oracle_sleep(&mut self,c:PhysicsConfig)->Result<(),StepError>{
            let (b,roots)=(&mut self.bodies,&self.roots);
        """+solver[start:end]+"""Ok(())}}""")
    for module in ['pass','sleep','arrange']:
        add(src/'solver.rs',Path('oracle/'+module+'.rs').read_text())
    path.write_text(path.read_text().replace("solver::probe_rows();","solver::probe_rows();solver::probe_passes(false);solver::probe_sleep(false);solver::probe_arrange(false);solver::probe_groups(false);"))
    path.write_text(path.read_text().replace('fn main() {','fn main() { if std::env::args().nth(1).as_deref()==Some("matrix"){solver::audit_matrix();solver::probe_passes(true);solver::probe_sleep(true);solver::probe_arrange(true);solver::probe_groups(true);return;}'))
    if plan:
        from fragments import admission
        add(src/'body.rs',admission(src))
        add(src/'solver.rs',Path('oracle/schedule.rs').read_text())
        path.write_text(path.read_text().replace('solver::probe_limits();','solver::probe_limits();solver::probe_schedule();body::probe_read();'))
    for name in ['geometry','broadphase']:
        add(src/(name+'.rs'),Path('oracle/'+name+'.rs').read_text())
    (s/'square.rs').write_text('['+squares[0]+']')
    diag=re.search(r'diag: (V::new\(.*?\))',(tests/'unit/relax.rs').read_text())[1]
    (s/'diag.rs').write_text(diag)
    spins=re.search(r"for spin in (\[.*?\])",(tests/'tumble.rs').read_text())[1]
    (s/'spins.rs').write_text(spins)
    run(*flags,'-Copt-level=0','-Cdebug-assertions=no',src/'lib.rs','-o','private_vectors',env=dict(os.environ,CARGO_PKG_NAME="exact-game-physics-2d"))
    lines=run(s/'private_vectors').splitlines(keepends=True)
    marker,=[line for line in lines if line.startswith('@minimum ')]
    _,arch,ieee=marker.split()
    assert ieee in ('true','false')
    e['minimum']=dict(arch=arch,ieee_zero=ieee=='true')
    diffs=[abs(int(x)-int(y)) for _,x,y in (line.split() for line in lines if line.startswith('@log2'))]
    e['log2f_vs_platform']=dict(inputs=len(diffs),differing=sum(bool(i) for i in diffs),max_ulp=max(diffs))
    return run(s/'vectors')+''.join(dict.fromkeys(line for line in lines if not line.startswith(('@log2','@minimum '))))

from replay import suite,mutations
def tested(file,count):
    report=json.loads(run(laser,'test',file,'--native-timeout-ms','3600000','--json'))
    assert report['ok'] and report['passed']==count and not report['failed'],report.get('failures')
    entry,=report['entries']
    assert entry['path']==file and entry['status']=='complete' and len(entry['tests'])==count
    assert all(t['status']=='passed' for t in entry['tests'])
    return report

def replay(code,rows):
    (s/'suite.lsrk').write_text(code+suite(code,rows))
    return tested('suite.lsrk',len(rows))
def bindings():
    run('clang','-O3','-ffp-contract=off','-c','abi/p2.c','-o','p2.o')
    run('ar','rcs','libp2.a','p2.o')
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=p2_bridge','abi/p2.rs',
        '-O','-L.','-lstatic=p2','-o','libp2_bridge.rlib')

def bench():
    from overlay import copy_source,add
    src=copy_source('bench')
    add(src/'geometry.rs','pub fn benchmark(p:&[Vec<V>]){Shapes2D::validate(p,&[]).unwrap()}')
    add(src/'lib.rs',Path('oracle/bench.rs').read_text())
    run(*rust(),src/'lib.rs','--extern','p2_bridge=libp2_bridge.rlib','-o','timed',env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d'))
    result=run('python3','-c','import resource,subprocess;subprocess.run(["./timed"],check=True);print("combined maxrss",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)')
    print(result)
    Path('oracle/bench.txt').write_text(platform.platform()+'\n'+result)

def faults(code,rows):
    seeds=[line.split('\t') for line in Path('oracle/mutations.tsv').read_text().splitlines()]
    (s/'faults.lsrk').write_text(mutations(code,rows,seeds))
    result=tested('faults.lsrk',len(seeds))
    return dict(rejected=result['passed'],seeds=seeds)
def run_stages(jobs):
    for job in jobs:
        folder=s/job
        produced={'latest':['integrated.json','physics-2d.log','wharf.log'],
            'trace':['calls.json'],'contacts':['contact_reference.log','contact_expanded.log'],
            'schedule-tests':['contact_expanded.log'],
            'body-tests':[name+'.log' for name in ('earlier_rows','authoring','compounds',
                'durable_save','kinematic','queries','topology')]}[job]
        before={p:p.stat().st_mtime_ns for p in map(folder.joinpath,produced) if p.is_file()}
        child=subprocess.run([root/'check.sh',job],env=dict(os.environ,P2_SCRATCH=str(folder)))
        for p in map(folder.joinpath,produced):
            if not p.is_file() or p.stat().st_mtime_ns==before.get(p):
                raise SystemExit(f'{job} returned {child.returncode} without writing {p.name}')

def extras():
    from ignored import extra,drawn
    from release import extra as release_tests
    from sweeps import replay as sweep_tests
    from wide import wide
    latest=s/'latest'
    target,workspace=latest/'integrated-target',latest/'integrated/game'
    extra(target,workspace,s/'extras/adapter')
    drawn(target,workspace,s/'extras/adapter')
    sweep_tests(target,workspace,s/'selected/adapter')
    for profile in [False,True]:
        release_tests(game,latest,s/'extra-release',profile,arms=['adapter'])
    wide(game,latest,s/'extra-release','adapter')

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    if mode not in ('all','adapted','report','latest','isolated','extra','differential','harvest','build','bridge','bench','replay','audit','audit-fast','faults','vectors',
                    'integrate','contacts','schedule-tests','body-tests','trace'):
        raise SystemExit('Unknown check '+mode)
    if mode=='isolated':return run_stages(['contacts','schedule-tests','body-tests','trace'])
    if mode=='extra':return extras()
    if mode not in ('build','audit','audit-fast','replay','faults') and not os.environ.get('RUST_TREE'):
        raise SystemExit('Set RUST_TREE to the pinned Rust checkout')
    from snapshot import snapshots,game_snapshot
    if mode not in ('audit','audit-fast') or Path('../../../base/snapshot').is_dir():
        e['base_snapshots']=snapshots()
        e['game_snapshot']=game_snapshot()
    if mode=='report':
        from results import report
        from snapshot import inventory
        manifest=json.loads((s/'verified.json').read_text())
        for key in ['base_snapshots','game_snapshot']:
            assert manifest[key]==e[key], f'{key} changed after verification'
        assert manifest['laser']==e['laser'] and manifest['rust']==e['rust']
        assert manifest['rustc']==run('rustc','--version').strip()
        manifest['coverage']=inventory()
        report(manifest,s/'stock.log',s/'latest',s/'contacts',s/'schedule-tests',s/'body-tests',
               s/'samples',s/'extras',s/'trace',s/'selected',s/'extra-release')
        return
    if mode=='all':
        subprocess.run([root/'check.sh','reference'],check=True)
    code=join(contacts=mode!='integrate',plan=mode not in ('integrate','contacts'),admit=mode not in ('integrate','contacts','schedule-tests'))
    path=Path('oracle/vectors.jsonl')
    # These malformed buffer descriptors are specific to the K boundary.
    # They do not count toward the comparison with valid Rust calls.
    boundary=list(map(json.loads,Path('oracle/transport.jsonl').read_text().splitlines()))
    e['modules']=write_graph(s,code)
    if mode in ('audit','audit-fast','replay','faults'):
        primary,alternate=expected(list(map(json.loads,path.read_text().splitlines())),False)
        fixtures=primary+alternate
    if mode=='audit-fast':
        from fast import fast
        return fast(code,fixtures+boundary,s,run,laser,os.environ['P2_FILE'])
    if sys.argv[1:]==['audit']:
        from audit import compare
        (s/'p2.lsrk').write_text(code)
        run(laser,'build','graph/p2.lsrk','--dev','--lean','--emit-abi','abi')
        run('clang','-O0','-fPIC','-shared','-ffp-contract=off','abi/p2.c','-lm','-o','audit.so')
        compare(code,fixtures+boundary,s)
        return
    if sys.argv[1:]==['faults']:
        print(faults(code,fixtures))
        return
    if sys.argv[1:]==['replay']:
        print("Passed",replay(code,fixtures)["passed"])
        return
    if sys.argv[1:]==["bridge"]:
        from overlay import copy_source
        from adapter import adapt
        src=copy_source("adapter")
        adapt(src)
        run(*rust(),"-Copt-level=0","-Cdebug-assertions=no","--crate-type=rlib",src/"lib.rs","--extern","p2_bridge=libp2_bridge.rlib","-o","libprobe.rlib",env=dict(os.environ,CARGO_PKG_NAME="exact-game-physics-2d"))
        return
    if sys.argv[1:]==['harvest']:
        (s/'harvest.jsonl').write_text(harvest(True))
        return
    e['rustc']=run('rustc','--version').strip()
    (s/'p2.lsrk').write_text(code)
    e['source_sha256']=hashlib.sha256(code.encode()).hexdigest()
    for arch in ['native64','wasm32']:
        r=json.loads(run(laser,'verify','graph/p2.lsrk','--lean','--target='+arch,'--json'))
        assert r['ok'] and r['lean_certify_ok']
        e[arch]=dict(approved=r['lean_approved_sites'],residual=r['lean_total_sites']-r['lean_approved_sites'])
    run(laser,'build','graph/p2.lsrk','--release','--lean','--emit-abi','abi')
    bindings()
    if sys.argv[1:]==['build']:return
    if mode=='trace':
        from calls import trace
        trace(run)
        return
    if mode=='body-tests':
        from contact_tests import exercise
        assert (s/'p2.lsrk').read_text()==code
        results=exercise(run,True,True)
        if any(not r['counts'] or r['counts'][1] for r in results.values()):raise SystemExit(1)
        return
    if mode=='schedule-tests':
        from contact_tests import exercise
        assert (s/'p2.lsrk').read_text()==code
        results=exercise(run,True)
        if not results['counts'] or results['counts'][1]: raise SystemExit(1)
        return
    if mode=='contacts':
        from contact_tests import exercise
        results=exercise(run)
        if not results['counts'] or results['counts'][1]: raise SystemExit(1)
        return
    if mode in ('integrate','latest'):
        from overlay import integration
        result=integration(run,mode=='latest')
        if any(not result[key]['counts'] or result[key]['counts'][1] for key in ['physics-2d','wharf']):
            raise SystemExit(1)
        return
    if sys.argv[1:]==['bench']:return bench()
    text=harvest(True)
    from replay import compare_harvest
    ieee=e['minimum']['ieee_zero']
    rows=bind(list(map(json.loads,text.splitlines())),ieee)
    primary,alternate=expected(list(map(json.loads,path.read_text().splitlines())),ieee)
    compare_harvest(code,rows,primary)
    e['minimum'].update(alternate_cases=len(alternate),fixture_sha256=hashlib.sha256(Path('oracle/minimum.jsonl').read_bytes()).hexdigest())
    (s/'native.jsonl').write_text(text)
    e['harvest_sha256']=hashlib.sha256(text.encode()).hexdigest()
    e['vectors_sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
    if sys.argv[1:]==['vectors']:return
    print("Comparing",len(rows),"Rust vectors",flush=True)
    from collections import Counter
    e["operations"]=dict(Counter(v[0] for v in rows))
    from audit import compare
    run('clang','-O3','-fPIC','-shared','-ffp-contract=off','abi/p2.c','-lm','-o','audit.so')
    compare(code,rows,s)
    compare(code,alternate,s)
    compare(code,boundary,s)
    from controls import controls,lifetime,zero_probe
    e['zero_probe']=zero_probe(s,run,code,ieee)
    e['adapter_controls']=controls(s,run,code,rows)
    e['arena_lifetime']=lifetime(s,run,code,rows)
    e['native_buffer_refusals']=boundary
    matrix=list(map(json.loads,run(s/'private_vectors','matrix').splitlines()))
    assert matrix
    compare(code,bind(matrix,ieee),s)
    e['row_matrix']=dict(operations=dict(Counter(v[0] for v in matrix)),native_matches=len(matrix))
    e['rejected_bypasses']=compare(code,rows,s,bypass=True)
    replay_rows=rows+alternate
    e["three_arm"]=replay(code,replay_rows)["passed"]
    print("Three arms passed",flush=True)
    run(laser,'build','suite.lsrk','--release','--target=wasm32','--lean','-o','suite.wasm')
    run('node',root/'oracle/wasm.mjs')
    e['wasm_passed']=len(replay_rows)
    e['mutations']=faults(code,replay_rows)
    assert set(e['operations'])==set(re.findall(r'(?m)^pub fn p2_(\w+)\(',code))
    assert set(e['operations'])<={seed[2] for seed in e['mutations']['seeds']}
    print(e['native64'],len(rows),'vectors',e['mutations']['rejected'],'faults rejected',flush=True)
    (s/'differential.json').write_text(json.dumps(e,indent=2)+'\n')
    (s/'verified.json').write_text(json.dumps(e,indent=2)+'\n')
    if mode in ('all','adapted'):
        subprocess.run([root/'oracle/sample.sh'],check=True)
        run_stages(['latest','contacts','schedule-tests','body-tests','trace'])
        extras()
        if mode=='all':
            subprocess.run([root/'check.sh','bench'],check=True,env=dict(os.environ,P2_SCRATCH=str(s/'bench')))
            subprocess.run([root/'check.sh','report'],check=True)
if __name__=='__main__':main()

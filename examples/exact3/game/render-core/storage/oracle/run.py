import collections
import json
import os
import platform
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from test_report import OPTIONS, validate as check_report
import re
import shutil
import subprocess

root=Path.cwd()
oracle=root/'oracle'
work=Path(sys.argv[1])
mode=sys.argv[2]
laser=os.environ['LASER']
rust=Path(os.environ.get('RUST_TREE','rust')).resolve()
game=rust/'game'
target=Path(os.environ['CARGO_TARGET_DIR'])
commands=[]
print('Storage logs in',work,flush=True)

def run(*args,cwd=work,negative=False,log=None,suite=False):
    cmd=list(map(str,args))
    p=subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    name=log or 'log'+str(len(commands))
    (work/name).write_text(p.stdout)
    short=' '.join(cmd).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR').replace(str(rust),'$RUST_TREE').replace(str(root),'$group').replace(str(root.parent),'$group/..').replace(laser,'$LASER')
    commands.append(dict(command=short,exit=p.returncode,log=name))
    if suite and p.returncode==101 and 'test result: FAILED.' in p.stdout:
        return p.stdout
    if (p.returncode!=0)!=negative:
        sys.exit(short+'\n'+p.stdout[-2200:])
    return p.stdout

def harvest():
    global flags
    report=run('cargo','build','-p','exact-game-render-core','--release','--offline','--locked','--message-format=json',cwd=game)
    deps={json.loads(line)['target']['name']:f for line in report.splitlines() if line.startswith('{')
          for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))}
    flags=['--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
           *['-Ldependency='+p for p in sorted({str(Path(f).parent) for f in deps.values()})],
           '--extern','exact_game_core='+deps['exact_game_core'],
           '--extern','exact_game_render_core='+deps['exact_game_render_core']]
    source=game/'render-core/src'
    if mode in ('check','smoke','focus'):
        global generated,large_probe
        probe=work/'generated'
        probe.mkdir()
        for name in ['poses','order','mirror']:
            shutil.copy(source/(name+'.rs'),probe)
        for name in ['generated.rs','order_cases.rs']:
            shutil.copy(oracle/name,probe)
        shutil.copy(oracle/"adapter/mirror.rs",probe/"adapted_mirror.rs")
        key_loans=(oracle/'adapter/key_loans.rs').read_text()
        assert key_loans.count('u32::MAX as usize')==1
        (probe/'key_loans.rs').write_text(key_loans.replace('u32::MAX as usize','7'))
        shutil.copytree(work/'abi',probe/'abi')
        with (probe/'adapted_mirror.rs').open('a') as f:
            f.write('\npub(super) fn pieces(d:&mut [u8],s:&[u8],cap:u32){transfer_parts(d,s,cap)}\n')
        run('rustc',*flags,probe/'generated.rs','-Lnative='+str(work),'-lstatic=storage','-o',probe/'probe',cwd=game)
        count=1000000 if mode=='check' else 4096
        result=run(probe/'probe',count).splitlines()
        large_probe=None
        if os.environ.get('STORAGE_LARGE_PROBE'):
            large_probe=result.pop(0)
            assert large_probe.startswith('4 GiB boundary '), large_probe
            print(large_probe,flush=True)
        answer,=result
        generated=int(answer)
        assert generated==count
        print('Generated comparisons per entry',generated,flush=True)
    (work/'mirror.rs').write_text((source/'mirror.rs').read_text()+'''
impl Dirty {
    pub fn raw(&self) -> &[(u32,u32)] { &self.runs }
}
''')
    for f in oracle.glob('*.rs'):
        shutil.copy(f,work)
    ends=(source.parent/'tests/pose_ends.rs').read_text()
    ticks=ends[ends.index('fn ticks()'):ends.index("/// A pose's translation")]
    poses=(source/'poses.rs').read_text()+ticks+(oracle/'poses.inc').read_text()
    (work/'poses.rs').write_text(poses)
    fixture=(source.parent/'tests/unit/span_bounds.rs').read_text()
    (work/'span_bounds.rs').write_text(fixture+'\npub(super) fn fixture(n:u32, seed:bool)->List{list(n,seed)}\n')
    original=(source/'order.rs').read_text().replace('../tests/unit/span_bounds.rs','span_bounds.rs')
    body=original+(oracle/'queries.inc').read_text()+(oracle/'exercise.inc').read_text()
    (work/'order.rs').write_text(body)
    run('rustc',*flags,'-C','debug-assertions=yes','--cfg','test',work/'reference.rs','-o',work/'reference',cwd=game)
    results=collections.defaultdict(list)
    for row in run('./reference').splitlines():
        case,data=row.split(' ',1)
        results[case].append(data)
    if mode in ('check','smoke','integrate','focus'):
        from prepare import order_module, poses_module
        (work/'poses.rs').write_text(poses_module(poses))
        (work/'order.rs').write_text(order_module(body))
        main=(work/'reference.rs').read_text().replace('mod mirror;', 'mod rc_native { include!("abi/storage.rs"); }\nmod mirror;')
        (work/'adapted.rs').write_text(main)
        run('rustc',*flags,'-C','debug-assertions=yes','--cfg','test',work/'adapted.rs',
            '-Lnative='+str(work),'-lstatic=storage','-o',work/'adapted',cwd=game)
        assert run('./adapted')==run('./reference'), 'native storage trace mismatch'
    return {k:'\n'.join(v)+'\n' for k,v in results.items()}

def build():
    shutil.copy(root.parent/'types.lsrk',work)
    src=(work/'types.lsrk').read_text()
    for path in (root/'sources.order').read_text().split():
        if path=='index.lsrk':
            sys.path.insert(0,str(root.parent/'oracle'))
            from providers import index_data
            src+='\n'+index_data()
        if path=='endpoints.lsrk':
            sys.path.insert(0,str(root.parent/'oracle'))
            from providers import pose_math
            src+='\n'+pose_math()
        shutil.copy(root/path,work)
        src+='\n'+re.sub(r'^from .*','',(work/path).read_text(),flags=re.M)
    (work/'storage.lsrk').write_text(src)
    run(laser,'build','mirror.lsrk','--release','--lean','--emit-abi','native')
    run(laser,'build','storage.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libstorage.a')
    run(laser,'build','storage.lsrk','--release','--lean','--target=wasm32','-o','storage.wasm')
    return src

def check():
    if mode=='record':
        for key,value in harvest().items():
            print(key,len(value.splitlines()))
            (oracle/(key+'.txt')).write_text(value)
        return
    src=build()
    if mode=='build': return
    data=harvest()
    for key,value in data.items():
        assert value==(oracle/(key+'.txt')).read_text(),key
    if mode in ('bench','profile'):
        if mode=='profile':
            from call_profile import instrument, profile
            instrument(work)
        def execute(name):
            if mode=='profile': profile(work,name)
            else: print(run('./'+name))
        shutil.copy(oracle/'adapter/mirror.rs',work/'adapted.rs')
        run('rustc',*flags,work/'bench.rs','-Lnative='+str(work),'-lstatic=storage','-o',work/'bench',cwd=game)
        execute('bench')
        from prepare import order_module
        original=(game/'render-core/src/order.rs').read_text()
        fast=original[:original.index('fn write(')]+(oracle/'batch.inc').read_text()+original[original.index('impl List {'):]
        trace=(oracle/'exercise.inc').read_text().split('pub fn decisions')[0]
        trace=(trace.replace('pub fn exercise() {','pub fn measure() -> u64 {')
               .replace('feed(list.directory_moves);','').replace('let before=list.planning_work();','')
               .replace('feed(list.planning_work()-before);','').replace('i%173==81','false'))
        trace=trace[:trace.index('super::words(')]+'hash }\npub fn memory()->usize {size_of::<List>()+size_of::<Chunks>()}\n'
        for name,body in [('shipping',original),('batched',fast),('section',order_module(original)),
                          ('integrated',order_module(original).replace('crate::mirror','crate::adapted'))]:
            (work/(name+'.rs')).write_text(body+trace)
        run('rustc',*flags,work/'order_bench.rs','-Lnative='+str(work),'-lstatic=storage','-o',work/'order_bench',cwd=game)
        execute('order_bench')
        from prepare import poses_module
        stock=(game/'render-core/src/poses.rs').read_text()
        compact=(stock[:stock.index('/// The free runs of the second range')]+(oracle/'compact_runs.inc').read_text()+
                 stock[stock.index('/// One slot range, with its pending'):])
        compact=compact.replace('slots: OrderedMap<(Scope, Owner), (u32, u32)>','slots: Buckets')
        compact+=(oracle/'compact_owners.inc').read_text()
        section=poses_module(stock)
        for name,body in [('stock',stock),('compact',compact),('pose_k',section),('pose_all',section.replace('crate::mirror','crate::adapted'))]:
            (work/(name+'.rs')).write_text(body+(oracle/'pose_work.inc').read_text())
        run('rustc',*flags,work/'pose_bench.rs','-Lnative='+str(work),'-lstatic=storage','-o',work/'pose_bench',cwd=game)
        execute('pose_bench')
        return
    tests=src+'\n'+(oracle/'replay.lsrk').read_text()+(oracle/'ordered.lsrk').read_text()+(oracle/'pose.lsrk').read_text()
    for k,rows in data.items():
        if k=='stream': continue  # separately compared by both native programs
        raw=b''.join(int(n).to_bytes(4,'little') for n in rows.split())
        blob=''.join('\\x%02x'%n for n in raw)
        tests+=f'\npub fn test_rc_{k}() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_replay_{k}(b"{blob}")\n'
    baseline=tests
    for name in Path('sources.order').read_text().split()[17:]:
        unit='\n'+re.sub(r'^from .*','',Path(name).read_text(),flags=re.M)
        assert baseline.count(unit)==1,name
        baseline=baseline.replace(unit,'')
    (work/'original-tests.lsrk').write_text(baseline)
    tests+='\n'+(oracle/'extra.lsrk').read_text()
    (work/'tests.lsrk').write_text(tests)
    if mode=='focus':
        from sweep import affected,functions
        selected=set()
        for name in os.environ['STORAGE_FOCUS'].split():
            selected.update(functions(Path(name).read_text()))
        (work/'focus.lsrk').write_text(affected(tests,selected))
        cases=check_report(run(laser,'test','focus.lsrk',*OPTIONS),'focus.lsrk')
        run(laser,'build','focus.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
        assert int(run('node',oracle/'wasm.js','subset'))==cases
        return
    verify=json.loads(run(laser,'verify','storage.lsrk','--json','--lean'))
    assert verify['ok'] and verify['lean_certify_ok']
    native=check_report(run(laser,'test','tests.lsrk',*OPTIONS),'tests.lsrk')
    run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    wasm=int(run('node',oracle/'wasm.js'))
    assert native==wasm
    if mode=='smoke': return
    if mode=='integrate':
        from integration import integrate
        result=integrate(run,work,rust,target,flags)
        (work/'integration.json').write_text(json.dumps(result,indent=2))
        return
    def pin(filename,key):
        if key=='LASER_PIN' and os.environ.get('K_PIN'): return os.environ['K_PIN']
        if os.environ.get(key): return os.environ[key]
        if 'KPORT' in os.environ:
            return (Path(os.environ['KPORT'])/filename).read_text().strip()
        return os.environ[key]
    compiler=pin('compiler-pin','LASER_PIN')
    os.environ['STORAGE_PIN']=compiler
    from reseed import check as verify_seeds, edits
    from audit_storage import audit
    if mode=='seeds':
        verify_seeds(work,compiler,True)
        return
    if mode=='sweep':
        from refresh import refresh
        refresh(work,compiler,Path('sources.order').read_text().split())
        print(audit(work,compiler))
        return
    assert mode=='check',mode
    seed_digest=verify_seeds(work,compiler)
    swept=audit(work,compiler)
    print('Mutation inputs verified',len(edits),swept,flush=True)
    from provider import provider
    shared=provider(run,work,data['compare'])
    version=run('rustc','--version',cwd=game).strip()
    assert version.startswith('rustc 1.100.1 ')
    evidence=dict(host=platform.platform(),commands=commands,rustc=version,
        exact3=pin('exact3-pin','EXACT3_PIN'), compiler=compiler,
        rungs={1:{k:verify[k] for k in ['total_fns','verified_fns','lean_total_sites','lean_approved_sites','lean_residuals']},
               2:dict(large_probe=large_probe,generated_per_entry=generated,generated_entries=['decode','encode','admit','mix','order_cmp','mirror_reserve','mirror_set','mirror_set_slice','mirror_write_run','mirror_truncate','mirror_drain','key_retain','key_candidate','key_compare'],inputs={k:len(v.splitlines()) for k,v in data.items() if k!='stream'},native_trace_operations=14240,generation_frames=512,scoped_owner_rounds=32,scoped_owner_operations=4032,mutations=len(edits),seed_digest=seed_digest,sweep=swept,instance_comparisons=shared,wasm=wasm,native=native,arms=3)})
    if not os.environ.get('RC_JOIN_CHECK'):
        from integration import integrate
        evidence['rungs'][3]=integrate(run,work,rust,target,flags)
    print('Storage Lean',verify['lean_approved_sites'],'of',verify['lean_total_sites'],
          'residuals',len(verify['lean_residuals']))
    print(evidence['rungs'][2])
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

check()

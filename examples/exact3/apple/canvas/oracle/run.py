import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from assemble import here, work, stage

laser=os.environ['LASER']
src=Path(os.environ['RUST_TREE']).resolve()
tree=work/'exact'
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
flags='--cfg exact_native --cfg exact_canvas_draw --cfg exact_apple_canvas --cfg exact_canvas_field_events --cfg exact_canvas_seek'
env=dict(os.environ,RUSTFLAGS=flags)
events=[]
def run(cmd,cwd=work,fail=False,log=None):
    cmd=list(map(str,cmd))
    e=env.copy()
    if sys.platform=='darwin' and cmd[:2]==[laser,'test']:e['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    p=subprocess.run(cmd,cwd=cwd,env=e,capture_output=True,text=True)
    if log:(work/log).write_text(p.stderr+p.stdout)
    events.append(dict(command=' '.join(cmd).replace(laser,'$LASER').replace(str(here.parent),'$APPLE').replace(str(work),'$WORK').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),exit=p.returncode))
    if bool(p.returncode)!=fail:
        print(p.stderr[-2400:],p.stdout[-900:])
        raise RuntimeError(events[-1])
    return p.stdout

def prepare():
    if not tree.exists():
        shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for name in ['apple/tool/src/recorded_canvas.rs','apple/tool/src/lib.rs','apple/tool/build.rs','apple/tool/src/build/canvas.rs','apple/src/lib.rs','apple/build.rs','apple/canvas/commands.rs','apple/canvas/session.rs','apple/canvas/min_content.rs']:
        dst=tree/name
        if not (src/name).exists():dst.unlink(missing_ok=True)
        elif not dst.exists() or dst.read_bytes()!=(src/name).read_bytes():shutil.copyfile(src/name,dst)
    examples=tree/'apple/examples'
    examples.mkdir(exist_ok=True)
    shutil.copyfile(here/'oracle/stock.rs',examples/'canvas_stock.rs')
    raw=run(['cargo','run','--offline','--locked','-p','exact-apple-session','--features','canvas-draw','--example','canvas_stock'],tree,log='stock.log')
    path=here/'oracle/stock.jsonl'
    if mode=='refresh':path.write_text(raw)
    assert raw==path.read_text(),'stock drift'
    shutil.copyfile(here/'oracle/roster.rs',examples/'canvas_roster.rs')
    roster=run(['cargo','run','--offline','--locked','-p','exact-apple-session','--features','canvas-draw','--example','canvas_roster'],tree,log='roster.log')
    assert roster==Path('oracle/roster.jsonl').read_text()
    return list(map(json.loads,raw.splitlines()))

def build():
    code=stage()
    (work/'unit.lsrk').write_text(code)
    result=json.loads(run([laser,'build','unit.lsrk','--symbol-prefix','applecanvas_','--release','--lean','--emit-abi','./abi','--static-lib','./libapple_canvas.a','--json']))
    assert result['ok'] and result['verification_mode']=='lean4'
    if os.environ.get('APPLE_LIBRARIES'):
        Path(os.environ['APPLE_LIBRARIES']).write_text(str(work/'libapple_canvas.a')+'\n')
    from owners import owners
    extra=owners(run,laser,work)
    return dict(owners=extra,approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])

from cases import commands, replay, shapes, rosters

def tests(rows):
    text=''.join(shapes(x for x in rows if isinstance(x,dict)))
    rows=[x for x in rows if isinstance(x,list)]
    text+=''.join(rosters(map(json.loads,Path('oracle/roster.jsonl').read_text().splitlines())))
    return text+replay(rows[0])+''.join(commands(rows[1:]))+Path('oracle/bounds.lsrk').read_text()+'\n'+Path('oracle/session_tests.lsrk').read_text()+'\n'+Path('oracle/publication.lsrk').read_text()

def exercise(rows):
    body=tests(rows)
    expected=body.count('pub fn test_apple_canvas_')
    code=stage()
    (work/'exercise_full.lsrk').write_text(code+'\n'+body)
    from test_reports import checked
    result=checked(run([laser,'test','exercise_full.lsrk','--json','--native-timeout-ms','3600000'],log='full.log'),['exercise_full.lsrk'])
    assert result['ok'] and result['passed']==expected and result['fuel_exhausted']==0
    assert [x['status'] for x in result['entries']]==['complete']
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    run([laser,'build','exercise_full.lsrk','--target=wasm32','--release','--lean','-o','full.wasm'])
    wasm=int(run(['node',here.parent/'oracle/wasm.js','full.wasm']))
    assert wasm==expected
    print('full',expected,'per arm')
    return dict(count=expected,arms=result['arms'],wasm=wasm)

if __name__=='__main__':
    if mode=='build': print(build())
    elif mode=='quick':exercise(list(map(json.loads,Path('oracle/stock.jsonl').read_text().splitlines())))
    else:
        import integration
        from check_native import native
        rows=prepare()
        report=json.loads(Path('evidence.json').read_text())
        assert [x['status'] for x in report['native'].pop('entries')]==['complete']
        version=run([laser,'--version'])
        report['compiler']=re.search('git=([0-9a-f]+)',version)[1]
        assert report['compiler']==os.environ['K_PIN']
        report['full_lean']=build()
        print('Lean',report['lean'],'full',report['full_lean'])
        cfg=run(['rustc','--print','cfg'])
        report['target_vendor']=re.search(r'^target_vendor="([^"]+)"',cfg,re.M)[1]
        report['extended']=exercise(rows)
        batches,multiple,records=native(run,tree,work)
        report['generated']['list_batches']=batches
        report['preflight_batches']=batches
        report['frame_rows']=batches
        report['record_lists']=records
        report['multi_list_batches']=multiple
        from owners import driver
        (work/'worker.rs').write_text(driver(report))
        run(['rustc','--edition=2021','--cfg','exact_canvas_measure','-O','worker.rs','-Lnative=.','-lstatic=apple_canvas_worker','-o','worker'])
        report['worker_traces']=int(run(['./worker']).strip())
        assert report['worker_traces']==report['pump_traces']==1024
        report['counter_profiles']=[]
        for overflow,debug in [('yes','no'),('no','yes')]:
            run(['rustc','--edition=2021','--cfg','exact_canvas_measure','-O','-Coverflow-checks='+overflow,
                 '-Cdebug-assertions='+debug,'worker.rs','-Lnative=.','-lstatic=apple_canvas_worker','-o','counters'])
            assert int(run(['./counters']))==1024
            report['counter_profiles'].append(dict(overflow=overflow,debug=debug))
        from owners import challenges
        report['owner_controls']=challenges(run,work)
        import stress
        generated,report['entry_controls']=stress.compare(run,tree,work,['drawers','widths','surfaces'])
        report['generated'].update(generated)
        import sweep
        report['commands']+=events
        report['rungs']={'1':'lean and full_lean','2':'scalar, extended, native, worker and mutation checks',
                         '3':'Cargo integration and omissions, subject to all profiles passing'}
        report['oracle_flags']=flags
        report['mutations']=sweep.verify()
        report['mutation_command']='./check.sh mutate'
        report['mutation_inputs']='oracle/mutation-inputs.json'
        report['integration']=integration.suite(src,tree,work,flags)
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        Path('feature-evidence.json').write_text(json.dumps(report['integration'],indent=2)+'\n')
        integration.validate(report['integration'],report['target_vendor']=='apple')
        report['omissions']=integration.omissions(tree,work,flags)
        report['rung3']=all(v['adapted']['exit']==0 for v in report['integration'].values())
        Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        print('Cargo omission controls refused:',list(report['omissions']))
        print('Full integration passed:',report['rung3'])

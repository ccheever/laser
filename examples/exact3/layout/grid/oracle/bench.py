import csv, json, re, sys
from pathlib import Path

def benchmark(run, flags, root, rust, abi, work):
    library = work/'libgd_native.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'names.rs','-Lnative='+str(abi),'-lstatic=gd','-o',library,cwd=rust)
    exe=work/'bench'
    run('rustc',root/'oracle/bench.rs',*flags,'--extern=gd_native='+str(library),'-o',exe,cwd=rust)
    for mode in ("repeat-template","block"):
        measure(run,exe,mode)

def measure(run,exe,mode):
    data=run(exe,mode)
    print(data,end='')
    rows=list(csv.DictReader(data.splitlines()))
    summary=dict(workload=mode,pairs=len(rows))
    for arm in ('k','rust_control'):
        ratios=sorted(100*(int(r[arm+'_ns'])/int(r['rust_ns'])-1) for r in rows)
        summary[arm+'_change_percent']=[round(ratios[i],2) for i in (3,7,11)]
    for arm in ('rust','k'):
        rss=[]
        for _ in range(3):
            args = ['-l'] if sys.platform == 'darwin' else ['-f', '%M maximum resident set size']
            result=run('time', *args,exe,mode,arm)
            assert rows[0]['checksum'] in result
            rss.append(int(re.search(r'(\d+)\s+maximum resident set size',result)[1]) * (1 if sys.platform == 'darwin' else 1024))
        summary[arm+'_rss_bytes']=rss
    print(summary)
    Path('oracle/'+mode+'.csv').write_text(data)
    Path('oracle/'+mode+'.json').write_text(json.dumps(summary,indent=2)+'\n')

def joined_benchmark(run,root,rust,abi,work,mode):
    """Both solver builds use a single layout API with the same read-only field accessors."""
    import os
    from integration import overlay
    dst=overlay(rust,abi,work)
    if mode=='profile':
        from calls import add_counters,profile
        names=add_counters(dst/'layout/grid/bindings')
    log=run('cargo','build','--offline','--locked','--release','--target-dir',work/'joined-release',
            '-p','exact-layout-grid','-p','exact-layout-block','--message-format=json',cwd=dst)
    libs={}
    for line in log.splitlines():
        if line.startswith('{'):
            for name in json.loads(line).get('filenames',[]):
                if name.endswith('.rlib'):
                    libs[Path(name).stem[3:].split('-')[0]]=Path(name)
    flags=['--edition=2021','-O','-Cpanic=abort','-Clto=thin']
    flags+=['-Ldependency='+str(d) for d in sorted({p.parent for p in libs.values()})]
    flags+=['--extern=exact_layout='+str(libs['exact_layout'])]
    # Compile the pinned Rust source and the adapter copy with identical flags.
    for label,tree in [('exact_layout_grid',rust),('grid_with_geometry',dst)]:
        extra=[] if tree==rust else ['--extern=gd_native='+str(libs['gd_native'])]
        run('rustc',tree/'layout/grid/src/lib.rs',*flags,'--crate-type=rlib',
            '--crate-name='+label,*extra,'-o',work/('lib'+label+'.rlib'),cwd=tree)
    flags+=['-Ldependency='+str(work),'--extern=gd_native='+str(libs['gd_native'])]
    for label in ('exact_layout_grid','grid_with_geometry'):
        flags+=['--extern='+label+'='+str(work/('lib'+label+'.rlib'))]
    fixture=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('fn run_frame(')[0]
    (work/'fixture.rs').write_text(fixture)
    os.environ['GEOMETRY_WORK']=str(work)
    if mode=='profile':
        return profile(run,root,rust,work,flags,libs,names)
    if mode=='matrix':
        exe=work/'matrix'
        run('rustc',root/'oracle/matrix.rs',*flags,'-o',exe,cwd=rust)
        accepted,refused,polls=map(int,run(exe).split())
        assert accepted+refused==512*3 and min(accepted,refused)>0 and polls>accepted+refused
        result=dict(accepted=accepted,refused=refused,polls=polls,seeds=512,budgets=[1,17,4294967295],
                    compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'])
        print(result,flush=True)
        (root/'oracle/matrix.json').write_text(json.dumps(result,indent=2)+'\n')
        return
    assert mode=='joined-bench'
    exe=work/'timing'
    run('rustc',root/'geometry/oracle/bench.rs',*flags,'-o',exe,cwd=rust)
    measure(run,exe,'joined-solve')
    lanes=(rust/'layout/grid/tests/grid_lanes.rs').read_text().split('#[test]')[0]
    (work/'lane_fixture.rs').write_text(lanes[lanes.index('use core::pin'):])
    exe=work/'lane_timing'
    run('rustc',root/'lanes/oracle/joined.rs',*flags,'-o',exe,cwd=rust)
    count=int(run(exe,'compare'))
    assert count==1024
    print('Mixed lane trees compared',count,flush=True)
    Path('lanes/oracle/mixed.json').write_text(json.dumps(dict(cases=count,seeds=512,
        budgets=[1,4294967295],compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN']),indent=2)+'\n')
    for mode in ('lane-resume','lane-cold'):
        measure(run,exe,mode)

    exe=work/'tx_timing'
    run('rustc',root/'lane_updates/oracle/bench.rs',*flags,'-o',exe,cwd=rust)
    os.chdir(root/'lane_updates')
    for mode in ('joined-append','joined-resize'):
        measure(run,exe,mode)

    os.chdir(root/'patch')
    exe=work/'patch_timing'
    run('rustc',root/'patch/oracle/bench.rs',*flags,'--extern=exact_layout_block='+str(libs['exact_layout_block']),'-o',exe,cwd=rust)
    for mode in ('joined-sparse','joined-dense'):
        measure(run,exe,mode)

    os.chdir(root/'position')
    exe=work/'position_timing'
    run('rustc',root/'position/oracle/bench.rs',*flags,'-o',exe,cwd=rust)
    measure(run,exe,'joined-position')

    os.chdir(root/'simple')
    exe=work/'simple_timing'
    run('rustc',root/'simple/oracle/bench.rs',*flags,'--extern=exact_layout_block='+str(libs['exact_layout_block']),'-o',exe,cwd=rust)
    for mode in ('joined-fixed','joined-flex'):
        measure(run,exe,mode)

import os,re,shutil
from pathlib import Path

def overlay(rust,work):
    tree=work/'workspace'
    tree.mkdir()
    for item in rust.iterdir():
        if item.name=='canvas-painter':
            shutil.copytree(item,tree/item.name)
        elif item.name not in ('.git','target'):
            (tree/item.name).symlink_to(item)
    return tree

def integrated(run,rust,work,src,evidence):
    tree=overlay(rust,work)
    ad=src/'oracle/adapter'
    dest=tree/'canvas-painter/dash/src'
    for f in ('cursor','dash','measure','lib'):
        shutil.copyfile(ad/(f+'.rs'),dest/(f+'.rs'))
    for f in dest.glob('*_tests.rs'):
        assert f.read_bytes()==(rust/'canvas-painter/dash/src'/f.name).read_bytes()
    os.environ['DASH_ABI']=str(work/'testabi/unit.rs')
    run(3,'rustc','--crate-name=dash_k','--crate-type=rlib','--edition=2021',ad/'binding.rs','-L',work,'-lstatic=unit')
    flags='\x1f'.join(['--extern',f'dash_k={work}/libdash_k.rlib','-L',str(work)])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,
                      DASH_TRACE='1',CARGO_TARGET_DIR=str(work/'target'))
    for pkg,expected in [('exact-canvas-painter-dash',32),('exact-canvas-painter',51)]:
        log=run(3,'cargo','test','--offline','--locked','-p',pkg,'--','--show-output','--test-threads=2',cwd=tree)
        (work/(pkg+'.log')).write_text(log)
        passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        calls=log.count('DashUnit.cut returned')
        print(pkg,passed,calls)
        assert passed==expected and calls>0
        methods=['DashUnit.accept','DashUnit.cut']
        if pkg.endswith('-dash'):
            methods+=['DashUnit.fixture','dash_eval_piece false','dash_eval_piece true']
            methods+=[f'dash_inspect {op}' for op in range(6)]
        counts={m:log.count(m+' returned') for m in methods}
        assert all(counts.values()),counts
        evidence['rungs']['3'][-1].update(passed=passed,cut_calls=calls,runtime_calls=counts)

def limits(run,rust,work,src,target,evidence):
    # Keep these tests separate from the 32 original cases.
    out=target/'debug'
    args=['-Ldependency='+str(d) for d in sorted({p.parent for p in out.rglob('*.rlib')})]
    for name in ['exact_canvas_painter','exact_gpu_painter']:
        args.extend(['--extern',name+'='+str(out/('lib'+name+'.rlib'))])
    for name,folder in [('stock',rust/'canvas-painter/dash/src'),('adapter',src/'oracle/adapter')]:
        root=work/name
        root.mkdir()
        (root/'lib.rs').write_text('mod cursor; mod measure;\n')
        for f in ['cursor.rs','measure.rs']:
            shutil.copyfile(folder/f,root/f)
        shutil.copyfile(src/'oracle/limits.rs',root/'measure_tests.rs')
        if name=='adapter':
            args.extend(['--extern','dash_k=libdash_k.rlib','-L',str(work)])
        run(2,'rustc','--edition=2024','--test',root/'lib.rs',*args,'-o',name+'.test')
        result=run(2,'./'+name+'.test')
        assert '4 passed' in result
        evidence['rungs']['2'][-1].update(passed=4)

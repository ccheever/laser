from link import libraries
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
    os.environ['DASH_ABI']=str(work/'testabi/unit.rs')
    flags='\x1f'.join(['--extern',f'dash_k={work}/libdash_k.rlib','-L',str(work)])
    os.environ.update(CARGO_ENCODED_RUSTFLAGS=flags,CARGO_ENCODED_RUSTDOCFLAGS=flags,
                      DASH_TRACE='1',CARGO_TARGET_DIR=str(work/'target'))
    def suite(pkg,stock):
        rung=2 if stock else 3
        log=run(rung,'cargo','test','--offline','--locked','-p',pkg,'--','--show-output','--test-threads=2',cwd=tree)
        (work/(pkg+('.stock.log' if stock else '.log'))).write_text(log)
        passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        assert passed>0
        methods=['DashUnit.accept','DashUnit.cut']
        if pkg.endswith('-dash'):
            methods+=['DashUnit.fixture','dash_eval_piece false','dash_eval_piece true']
            methods+=[f'dash_inspect {op}' for op in range(6)]
        counts={m:log.count(m+' returned') for m in methods}
        calls=counts['DashUnit.cut']
        print(pkg,passed,calls)
        evidence['rungs'][str(rung)][-1].update(passed=passed,cut_calls=calls,runtime_calls=counts)
        return passed,counts

    def through_k(counts):
        return all(counts.values())

    # Negative control. Leave every adapter entry on the real Rust bodies.
    # The tests must pass, but the same integration gate must reject them.
    baseline={}
    for pkg in ['exact-canvas-painter-dash','exact-canvas-painter']:
        baseline[pkg],calls=suite(pkg,True)
        assert not any(calls.values()) and not through_k(calls)
    evidence['stock_bypass_rejected']=list(baseline)
    for f in ('cursor','dash','measure','lib'):
        shutil.copyfile(ad/(f+'.rs'),dest/(f+'.rs'))
    for f in dest.glob('*_tests.rs'):
        assert f.read_bytes()==(rust/'canvas-painter/dash/src'/f.name).read_bytes()
    for pkg,expected in baseline.items():
        passed,calls=suite(pkg,False)
        assert passed==expected and through_k(calls),calls

def limits(run,rust,work,src,target,evidence):
    # Keep these tests separate from the 32 original cases.
    args=libraries(run,rust,['exact-canvas-painter','exact-gpu-painter'])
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
        passed=int(re.search(r'test result: ok\. (\d+) passed',result)[1])
        assert passed==(src/'oracle/limits.rs').read_text().count('#[test]')
        evidence['rungs']['2'][-1].update(passed=passed)

def loans(run,rust,work,src,evidence):
    args=libraries(run,rust,['exact-canvas-painter','exact-gpu-painter','exact-canvas-painter-dash'])
    os.environ['DASH_ABI']=str(work/'testabi/unit.rs')
    run(2,'rustc','--crate-name=dash_k','--crate-type=rlib','--edition=2021',src/'oracle/adapter/binding.rs','-L',work,'-lstatic=unit')
    run(2,'rustc','--edition=2024','-O',src/'oracle/loans.rs',*args,'--extern','dash_k=libdash_k.rlib','-L',work,'-o','loans')
    result=run(2,'./loans')
    summary,loans=result.splitlines()
    counts=list(map(int,re.fullmatch(r'accept (\d+) (\d+) (\d+)',summary).groups()))
    assert sum(counts)>=1_000_000
    evidence['generated_accept']=dict(zip(['unpaired','solid','active'],counts))
    count=int(re.fullmatch(r'(\d+) split loans',loans)[1])
    assert count>0
    evidence['rungs']['2'][-1].update(passed=count)

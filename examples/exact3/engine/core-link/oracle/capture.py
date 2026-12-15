"""Run unedited reference tests with a forwarding observer on compilation."""
import os,re
def capture(root,rust,work,run,evidence):
    crate=rust/'engine/core-link'
    args=(work/'deps').read_text()
    (work/'observer').write_text(args.replace('--extern=contract=','--extern=original='))
    run(2,'rustc','--edition=2021','@observer','--crate-name=observed_contract','--crate-type=rlib',root/'oracle/capture.rs','-o','libobserved_contract.rlib')
    test_args=re.sub(r'--extern=contract=.*','--extern=contract=libobserved_contract.rlib',args)
    test_args+=next(s for s in (work/'benchdeps').read_text().splitlines() if s.startswith('--extern=exact_core='))+'\n'
    (work/'test_args').write_text(test_args)
    path=work/'capture.jsonl'
    path.write_text('')
    os.environ.update(CARGO_MANIFEST_DIR=str(crate),CL_CAPTURE=str(path))
    os.environ['CARGO_BIN_EXE_exact-core-link']=str(work/'stock')
    for target in ['colour_roles_admission','column','components','product_native','tier2_selected']:
        os.environ['CL_SUITE']=target
        run(2,'rustc','--edition=2021','@test_args','--test',crate/'tests'/f'{target}.rs','-o','observe')
        before=len(path.read_text().splitlines())
        log=run(2,work/'observe','--test-threads=1',cwd=crate,reference=target)
        m=re.search(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        assert m
        evidence['rungs']['2'][-1].update(passed=int(m[1]),ignored=int(m[3]),plans=len(path.read_text().splitlines())-before)
    for name in ('CARGO_MANIFEST_DIR','CL_CAPTURE','CARGO_BIN_EXE_exact-core-link','CL_SUITE'):
        del os.environ[name]
    return path.read_text()

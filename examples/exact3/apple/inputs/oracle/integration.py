"""Compile a scratch input module against the very dependencies Cargo resolved.

The new Cargo directory layout puts dependencies in distinct -L directories.
Use the artifact list for both original and mixed builds. The selected dependent
has a unit suite in images/src/lib.rs, compiled by the vectors package.
"""
from pathlib import Path
import os, re, sys
from adapter.install import install
from linked import libraries

def extern(libs, names):
    result=[]
    for name in names.split():
        parts=name.split('=')
        result.extend(['--extern',parts[0]+'='+libs[parts[-1]]])
    return result

def totals(output):
    results=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
    assert results,output[-500:]
    return dict(passed=sum(int(n) for n,_ in results),ignored=sum(int(n) for _,n in results))

def baseline(run,tree,pkg):
    result=totals(run('cargo','test','--offline','--locked','-p',pkg,cwd=tree))
    assert result['passed']>0
    return result

def integrated(run,tree,root):
    src=install(tree,root)
    env=os.environ
    env['RUST_TEST_THREADS']='2'
    stock={}
    mixed={}
    inputs='exact-apple-inputs'
    vectors='exact-apple-vectors'
    direct='exact_apple_session exact_engine_api exact_engine_worker exact_loader exact_scene serde_json'
    dev='contract exact_core_engine exact_plan'
    for pkg in [inputs,vectors]:
        stock[pkg]=baseline(run,tree,pkg)
        flags,libs=libraries(run,tree,pkg)
        args=['rustc','--edition=2021','--crate-name','exact_apple_inputs','--cfg','feature="captured-carrier"',
              *flags,'-L',root,'-l','static=inputs','-l','static=fixture',*extern(libs,direct),src/'lib.rs']
        env['CARGO_MANIFEST_DIR']=str(tree/'apple/inputs')
        if pkg==inputs:
            mac=' exact_engine_cost libc' if sys.platform=='darwin' else ''
            command=[*args,'--test',*extern(libs,dev+mac),'-o',root/'input_tests']
            run(*command)
            mixed[pkg]=totals(run(root/'input_tests',cwd=tree/'apple/inputs'))
            library=root/'libexact_apple_inputs.rlib'
            run(*args,'--crate-type=rlib','-o',library)
            if mac:
                libs['exact_apple_inputs']=str(library)
                run('rustc','--edition=2021','--test',src/'tests/scroll_window_cost.rs',
                    *flags,*extern(libs,direct+mac+' exact_apple_inputs contract exact_plan exact_core_engine'),
                    '-o',root/'scroll_cost')
                more=totals(run(root/'scroll_cost',cwd=tree/'apple/inputs'))
                for key,value in more.items(): mixed[pkg][key]+=value
        else:
            library=root/'libexact_apple_inputs.rlib'
            run(*args,'--crate-type=rlib','-o',library)
            libs['exact_apple_inputs']=str(library)
            env['CARGO_MANIFEST_DIR']=str(tree/'apple/vectors')
            target=tree/'apple/images/src/lib.rs'
            deps='exact_image_api exact_apple_session exact_apple_inputs exact_engine_api exact_scene=exact_scene_images exact_core_scene=exact_scene serde_json contract exact_core_engine'
            run('rustc','--edition=2021','--test','--crate-name','exact_apple_vectors',
                target,*flags,*extern(libs,deps),'-o',root/'vector_tests')
            mixed[pkg]=totals(run(root/'vector_tests',cwd=tree/'apple/vectors'))
        assert stock[pkg]==mixed[pkg],(stock,mixed)
    return dict(stock=stock,mixed=mixed,dependent=vectors,scope='partial body replacement only')

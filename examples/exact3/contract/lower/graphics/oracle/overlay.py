from pathlib import Path
import os, shutil, re
here=Path(__file__).resolve().parent

def stage(tree,work):
    stage=work/'workspace'
    def link(src,dst,skip):
        dst.mkdir(exist_ok=True)
        for f in src.iterdir():
            if f.name not in (skip,'.git','target') and not (dst/f.name).is_symlink():
                (dst/f.name).symlink_to(f)
    link(tree,stage,'contract')
    link(tree/'contract',stage/'contract','lower')
    lower=stage/'contract/lower'
    if lower.exists(): shutil.rmtree(lower)
    shutil.copytree(tree/'contract/lower',lower)
    return stage,lower/'src'

def harvest(tree,work,run):
    workspace,lower=stage(tree,work)
    (lower/'graphics_tree.rs').write_text((here/'adapter/tree.rs').read_text())
    shutil.copyfile(here/'adapter/projection.rs',lower/'graphics_projection.rs')
    raw=(lower.parent/'tests/svg_conditions.rs').read_text().replace('contract_lower::','crate::')
    # Record after the owner-deletion fixture has modified the checked tree.
    raw=re.sub(r'(?m)^( +)(?=(?:match crate::lower_all|let (?:plan|error) = crate::lower\())',
        r'\1super::inspect(&checked.expanded.root.view,&checked.expanded.owners);\n\1',raw)
    assert raw.count('super::inspect')==4
    with (lower/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod graphics_inputs;\n')
    (lower/'graphics_inputs.rs').write_text((here/'trees.rs').read_text()+'\nmod colors {\n'+(here/'colors.rs').read_text()+'\n}'+'\nmod fixtures {\n'+raw+'\n}\n')
    log=run('capture','cargo','test','--offline','--locked','-p','contract-lower','--lib','graphics_inputs::','--','--nocapture','--test-threads=1',cwd=workspace)
    return re.findall('VECTOR ([^\n]+)',log)

def integrate(tree,work,run):
    from adapter.install import install
    stage_dir,lower=stage(tree,work)
    install(lower)
    ffi=work/'libcl_ffi.rlib'
    run('bindings','rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
        'abi/graphics.rs','-O','-L','.','-l','static=graphics','-o',ffi)
    flags=f'-L dependency={work} --extern cl_ffi={ffi}'
    os.environ.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
    results={}
    for package in ('contract-lower','exact-core-eval'):
        log=run(package,'cargo','test','--offline','--locked','--no-fail-fast','-p',package,cwd=stage_dir)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored=[sum(map(int,x)) for x in zip(*counts)]
        assert passed and not failed
        if package=='contract-lower':
            tests=re.findall(r'#\[test\]\s+fn (\w+)',(lower.parent/'tests/svg_conditions.rs').read_text())
            assert len(tests)==4 and all('test '+name+' ... ok' in log for name in tests)
        results[package]=dict(passed=passed,failed=failed,ignored=ignored)
        print(package,results[package],flush=True)
    return results

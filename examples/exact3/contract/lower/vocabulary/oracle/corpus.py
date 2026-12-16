"""Run supplemental application fixtures in the original and adapted crates."""
from vocabulary_bypass import instrument, skipped, build_bypasses
import re
import json
import os
import subprocess
from pathlib import Path

def compare(work,tree,abi,records):
    root=work/'fixture'
    root.mkdir(exist_ok=True)
    (root/'app.json').write_text('{"host":{"ios":{},"tvos":{},"macos":{}}}')
    os.environ['VOCAB_FIXTURE']=str(root)
    paths={}
    search=set()
    for line in records.splitlines():
        row=json.loads(line)
        if row['reason']!='compiler-artifact': continue
        for f in row['filenames']:
            search.add(Path(f).parent)
            if f.endswith('.rlib'): paths[row['target']['name']]=Path(f)
    args=['rustc','--edition=2021','-C','panic=abort','-L',str(work)]
    for directory in sorted(search): args+=['-L','dependency='+str(directory)]
    def compile_file(src,name,extern,*extra):
        cmd=[*args,*extra,src,'-o',work/name]
        for dep in extern: cmd+=['--extern',f'{dep}={paths[dep]}']
        subprocess.run(cmd,check=True)
    deps=['contract_lower','contract_analyze','contract_syntax','contract_types','exact_kernel_style','exact_plan']
    compile_file('oracle/corpus.rs','original',deps)
    def execute(name):
        with (work/(name+'.out')).open('wb') as f: subprocess.run([work/name],stdout=f,check=True)
        return (work/(name+'.out')).read_text()
    expected=execute('original')
    assert 'style-undrawn' in expected and 'lower-gesture-spec' in expected
    assert 'set 2 times' in expected
    assert expected.count('is not a valid `color`')>=2
    assert sum('notacolor' in line and line.startswith('lower Err(') for line in expected.splitlines())==2
    assert '[lower-appearance] `background-color`' in expected
    rows=expected.splitlines()
    assert sum(line.startswith('paint ') for line in rows)==13
    classes=[line for line in rows if line.startswith('class-host ')]
    assert len(classes)==2 and all('style-undrawn' in line and 'set at line 2' in line for line in classes),classes
    sliders=[line for line in rows if line.startswith('slider ')]
    assert len(sliders)==4 and sum(line.endswith('Ok(())') for line in sliders)==2
    assert sum('[lower-attr-tag]' in line for line in sliders)==2
    from adapter.install import install
    import shutil
    lower=work/'corpus/contract/lower'
    if lower.exists(): shutil.rmtree(lower)
    shutil.copytree(tree/'contract/lower',lower)
    install(lower/'src')
    with (lower/'src/lib.rs').open('a') as f: f.write('\nextern crate cl_ffi;\n')
    probed=instrument(abi,work)
    build_entries=build_bypasses(work,tree,probed)
    compile_file(probed,'libcl_ffi.rlib',[],'--crate-name','cl_ffi','--crate-type','rlib')
    paths['cl_ffi']=work/'libcl_ffi.rlib'
    os.environ.update(OUT_DIR=str(work),CARGO_MANIFEST_DIR=str(lower),CARGO_PKG_VERSION='0.1.0')
    compile_file(lower/'src/lib.rs','libcontract_lower.rlib',
                 deps[1:]+['exact_svg_file','exact_route','exact_motion','exact_num',
                          'exact_color','exact_forma','icu_locale','sha2','serde_json','cl_ffi'],
                 '--crate-name','contract_lower','--crate-type','rlib')
    paths['contract_lower']=work/'libcontract_lower.rlib'
    compile_file('oracle/corpus.rs','adapted',deps,'-l','static=vocabulary')
    result=execute('adapted')
    assert result==expected,'compare original.out and adapted.out'
    entries=set()
    for module in ('vocab','dataset','editor_grammar','style_hosts','part_colors'):
        entries.update(re.findall(r'cl_ffi::(\w+)',(lower/'src'/(module+'.rs')).read_text()))
    expected_entries=Path('oracle/entries.txt').read_text().splitlines()
    observed=['build '+name for name in build_entries]+['runtime '+name for name in sorted(entries)]
    assert observed==expected_entries,sorted(set(observed)^set(expected_entries))
    runtime=skipped([work/'adapted'],expected.encode(),entries)
    return len(expected.splitlines()),dict(build=build_entries,runtime=runtime,skipped=len(build_entries)+len(runtime),discarded=len(build_entries)+len(runtime))

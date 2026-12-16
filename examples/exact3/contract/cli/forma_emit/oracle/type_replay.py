"""Replay the two Plan inputs through the sibling emitter in isolation."""
from pathlib import Path
import importlib.util,json,os,re,shutil

def capture(tree,source,oracle):
    fixture=(source/'tests/it/forma_gen.rs').read_text()
    parts=['use std::path::PathBuf;\nuse std::process::Command;\n',
           fixture[fixture.index('const DESIGN:'):fixture.index('fn gen(')]]
    for key in ['the_types_carry_a_colour_token_union','contract_types_follows_exports']:
        start=fixture.index('fn '+key+'()')
        parts.append(fixture[start:fixture.index('\n}',start)+2])
    body='\n'.join(parts).replace('let types = contract::typescript(&plan).unwrap();',
        'let types = contract::typescript(&plan).unwrap();\n    capture_types(&plan,None,17,&types);')
    body=body.replace('let types = String::from_utf8_lossy(&out.stdout);','''let types = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{:?}",out.stderr);
    let path=dir.join("app.contract");
    let (plan,_)=contract::compile_path_all_unchecked(&path,false).unwrap();
    let exports=contract::design_exports(&path);
    let expected=contract::typescript_exporting(&plan,exports.as_deref(),&[]).unwrap();
    assert_eq!(types,expected);
    capture_types(&plan,exports.as_deref(),20,&expected);''')
    (tree/'fe_types.rs').write_text(body+'\n'+(oracle/'types.rs').read_text())
    shutil.copyfile(oracle.parent/'vendor/emit/oracle/adapter/view.rs',tree/'fe_view.rs')
    with (tree/'main.rs').open('a') as f: f.write('\nmod fe_view;\nmod fe_types;\n')

def answers(work):
    return ''.join((work/f'types-{mode}.json').read_text()+'\n' for mode in (17,20))

def module(name):
    spec=importlib.util.spec_from_file_location('emit_'+name,'oracle/'+name+'.py')
    m=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m

def verify(work,laser,run):
    cases=[json.loads(x) for x in Path('oracle/types.jsonl').read_text().splitlines()]
    assert [c[1] for c in cases]==[17,20]
    out=work/'type-declarations'
    out.mkdir(exist_ok=True)
    root=Path.cwd()
    try:
        # The sibling's join imports the lead's modules relative to emit.
        stage=out/'cli'
        shutil.copytree('vendor/emit',stage/'emit',dirs_exist_ok=True)
        shutil.copyfile('../shared.lsrk',stage/'shared.lsrk')
        (stage/'shared').mkdir(exist_ok=True)
        for name in ['context','compile_call','diagnostics','source_graph','source_table','ts_nodes']:
            shutil.copyfile('../shared/'+name+'.lsrk',stage/'shared'/(name+'.lsrk'))
        os.chdir(stage/'emit')
        src=module('join').assemble(out,Path('order').read_text().split())
        tests=''.join(module('vectors').tests(cases))
    finally:
        os.chdir(root)
    (out/'bindings.lsrk').write_text(src)
    run(1,[laser,'build','bindings.lsrk','--release','--lean','--static-lib','libbindings.a'],cwd=out)
    run(1,[laser,'build','bindings.lsrk','--target=wasm32','--release','--lean'],cwd=out)
    (out/'types.lsrk').write_text(src+tests)
    run(2,[laser,'test','types.lsrk'],cwd=out)
    broken,count=re.subn(r'(?m)^pub fn cli_typescript(?:_exporting)?\(.*?:\n(?:\tfacets [^\n]+\n)?',
                         lambda m:m[0]+'\tif true: return 0\n',src)
    assert count==len(cases)
    (out/'type_fault.lsrk').write_text(broken+tests)
    failures=run(2,[laser,'test','type_fault.lsrk'],True,cwd=out)
    assert failures.count('FAIL test_cli_emit_')==count

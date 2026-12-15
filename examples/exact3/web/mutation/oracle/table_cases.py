"""Compare the actual script excerpt against K with generated census values."""
import os,shutil
from pathlib import Path

def generated(work,item,run):
    src=(Path(os.environ['RUST_TREE'])/'web/src/mutation.rs').read_text()
    a=src.index('        let targets = serde_json::json!([')
    b=src.index('        let css_names:',a)
    (work/'table-reference.rs').write_text('{\n'+src[a:b]+'}\n')
    (work/'table-adapter.rs').write_text('{\n'+Path('oracle/adapter/tables.rs').read_text()+'}\n')
    (work/'escape.rs').write_text(item('sanitize','escape_inline_script'))
    (work/'inspector.rs').write_text(item('mutation_host','inspector_sites'))
    shutil.copy('oracle/adapter/census.rs',work)
    shutil.copy('oracle/adapter/bridge.rs',work)
    c=src.index('        js.push_str(if routed {',b)
    (work/'schema-reference.rs').write_text('{\n'+src[b:c]+'}\n')
    (work/'schema-adapter.rs').write_text('{\n'+Path('oracle/schema_projection.rs').read_text()+'}\n')
    shutil.copy('oracle/schema_cases.rs',work)
    shutil.copy('oracle/table_cases.rs',work)
    os.environ['BINDINGS']=str(work/'webmutation.rs')
    os.environ['TABLE_BRIDGE']=str(work/'bridge.rs')
    root=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    deps=[root/'deps'] if (root/'deps').exists() else sorted((root/'build').glob('*/*/out'))
    libs=sorted(p for d in deps for p in d.glob('libserde_json-*.rlib'))
    assert libs,'run focused Rust suites first'
    response=work/'dependencies.txt'
    response.write_text(''.join('-Ldependency='+str(d)+'\n' for d in deps))
    run('rustc','--edition=2021','-O',work/'table_cases.rs','-L',work,'-lstatic=webmutation',
        '--extern','serde_json='+str(libs[0]),'@'+str(response),'-o',work/'table_cases')
    n=int(run(work/'table_cases'))
    assert n==1000000
    return dict(tables=n,style_schema=n)

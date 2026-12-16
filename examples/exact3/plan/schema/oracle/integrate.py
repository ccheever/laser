"""Overlay only the build sources. Tests and real dependent stay byte-identical."""
import gzip
import json
import os
import re
import shutil

def declarations(original,modules=True):
    # Keep only the argument types referenced by the two Rust companion APIs.
    def part(a,b):
        return original[original.index(a):original.index(b)]
    shape=part('#[path = "build/check_code.rs"]','#[path = "build/collection.rs"]') if modules else ''
    shape+=part('const LENT_TABLES','#[derive(Deserialize)]')
    shape+='struct Schema { header: Vec<Field>, tables: Vec<Table> }\n'
    shape+=part('struct Table {','struct Opcode {')
    shape+=part('#[derive(Clone)]','fn parse_codec(')
    return re.sub(r'(?m)^[ \t]*(?:#\[derive\(Deserialize\)\]|#\[serde\(.*\)\])\n','',shape)

def integrate(run, work, rust, src):
    root=work/'workspace'
    root.mkdir()
    for child in rust.iterdir():
        if child.name!='plan':
            (root/child.name).symlink_to(child)
    plan=root/'plan'
    shutil.copytree(rust/'plan',plan)
    adapter=src/'oracle/adapter'
    original=(plan/'build.rs').read_text()
    shape=declarations(original)
    assert not re.search(r'serde|Deserialize|BTreeMap|sort\b|format!',shape+
        (adapter/'build.rs').read_text()+(adapter/'projection.rs').read_text())
    shutil.copy(adapter/'projection.rs',plan)
    (plan/'shape.rs').write_text(shape)
    (plan/'build/rows.rs').unlink()
    shutil.copy(adapter/'build.rs',plan)
    shutil.copy(adapter/'digest.rs',plan/'build')
    for folder in ['tests','observe','src','tables']:
        for file in (rust/'plan'/folder).rglob('*'):
            if file.is_file():
                assert file.read_bytes()==(plan/file.relative_to(rust/'plan')).read_bytes()
    os.environ['SCHEMA_BINDINGS']=str(work/'rowsabi/rows.rs')
    run(3,run(3,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021',
        '--crate-type=rlib','--crate-name=schema_rows',adapter/'rows.rs',
        '-L.','-lstatic=rows','-o','libschema_rows.rlib')
    # Exercise the same panic-aware harvester through the hosted ABI.
    if (work/'harvest_flags.json').exists():
        case=work/'adapter'
        case.mkdir()
        for p in [src/'oracle/harvest.rs',adapter/'digest.rs',work/'format.json']:
            (case/p.name).symlink_to(p)
        run(3,run(3,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021',
            'adapter/harvest.rs',*json.loads((work/'harvest_flags.json').read_text()),
            '-L.','--extern=schema_rows='+str(work/'libschema_rows.rlib'),'-o','adapter_harvest')
        assert run(3,'./adapter_harvest').encode()==gzip.decompress((src/'oracle/vectors.gz').read_bytes())
    from probes import adapter_checks
    checks=adapter_checks(run,work,rust,src,run(3,'rustup','which','rustc',cwd=rust).strip())
    flags='-Ldependency='+str(work)+'\x1f--extern=schema_rows='+str(work/'libschema_rows.rlib')
    os.environ['CARGO_ENCODED_RUSTFLAGS']=flags
    os.environ['CARGO_ENCODED_RUSTDOCFLAGS']=flags
    os.environ['CARGO_TARGET_DIR']=str(work/'target')
    for crate in ['exact-plan','exact-plan-observe']:
        log=run(3,'cargo','test','--offline','--locked','-p',crate,cwd=root)
        (work/(crate+'.log')).write_text(log)
        print('\n'.join(x for x in log.splitlines() if 'test result:' in x))
    run(3,'rustc','--edition=2021','--test',src/'oracle/boundary.rs',
        '-L.','--extern=schema_rows='+str(work/'libschema_rows.rlib'),'-o','boundary')
    run(3,'./boundary')
    return checks

"""Overlay only the build sources. Tests and real dependent stay byte-identical."""
import gzip
import json
import os
import re
import shutil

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
    shape=original[original.index('use serde'):original.index('fn parse_codec')]
    shape=shape.replace('#[path = "build/rows.rs"]\nmod rows_code;','')
    shape=re.sub(r'(?m)^[ \t]*(?:#\[derive\(Deserialize\)\]|#\[serde\(.*\)\]|use serde::Deserialize;)\n','',shape)
    assert 'fn ' not in shape and 'Deserialize' not in shape and 'serde' not in shape
    # Envelope and AccountOrigin both deserialize Vec<Field> from their
    # separate collection.json. The format.json path only projects K tokens.
    assert shape.count('struct Field {')==1
    shape=shape.replace('struct Field {','#[derive(serde::Deserialize)]\nstruct Field {')
    shape=shape.replace('{BTreeMap, BTreeSet}','BTreeMap').replace('use std::fmt::Write as _;\n','')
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

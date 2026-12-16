"""Audit the frozen Plan field labels against the pinned Format-7 schema."""
import json, os, struct
from pathlib import Path

def constants(tree):
    schema=json.loads((tree/'plan/tables/format.json').read_text())
    fields={t['name']:[f['name'] for f in t['fields']] for t in schema['tables']}
    fields['header']=[f['name'] for f in schema['header']]+['ext_features','compiler_identity','pool_mask']
    fields['directory']=['table_id']
    fields['resource_pages']+=['args','gate']
    fields['list_maxima']+=['count']
    starts, offsets, text = [0], [0], bytearray()
    for labels in fields.values():
        for label in labels:
            text.extend(label.encode())
            offsets.append(len(text))
        starts.append(len(offsets)-1)
    def packed(values):
        return ''.join('\\x%02x'%b for v in values for b in struct.pack('<H',v))
    return ('// Format-7 field labels in wire order, then header and directory. Audited by oracle/fields.py.\n'
            f'const APPLE_TABLE_STARTS: Slice[u8]=b"{packed(starts)}"\n'
            f'const APPLE_FIELD_STARTS: Slice[u8]=b"{packed(offsets)}"\n'
            f'const APPLE_FIELD_TEXT: Slice[u8]=b"{text.decode()}"\n')

if __name__=='__main__':
    print(constants(Path(os.environ['RUST_TREE'])),end='')

def harvest(root,tree,work,run,refresh=False):
    import runpy, shutil
    assert constants(tree)==(root/'diagnostic_fields.lsrk').read_text()
    provider=root/'vendor/plan/codec/oracle'
    shutil.copyfile(tree/'plan/tables/format.json',work/'format.json')
    runpy.run_path(str(provider/'names.py'))['write'](work)
    errors=(provider/'adapter/errors.rs').read_text()
    oracle=work/'reference_errors.rs'
    oracle.write_text(errors.replace('use crate::{','use exact_plan::{table_id, '))
    driver=tree/'apple/examples/apple_diagnostics.rs'
    driver.write_text(f'#[path="{oracle}"] mod reference;\n'+(root/'oracle/diagnostic_vectors.rs').read_text())
    try:
        run(['cargo','build','--offline','--locked','-p','exact-apple-session','--example','apple_diagnostics'],tree)
        data=run([Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_diagnostics'],tree)
        path=root/'oracle/diagnostics.txt'
        if refresh: path.write_text(data)
        assert data==path.read_text()
        return len(data.splitlines())
    finally:
        driver.unlink()

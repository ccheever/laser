"""Generate consumers of every frozen declaration and cross-module record call."""
from pathlib import Path
import re, shutil

def probe(src, work):
    shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
    types = (work/'types.lsrk').read_text()
    records = re.findall(r'^pub record (\w+):\n((?:  \w+: \w+\n)+)', types, re.M)
    assert len(records) == types.count('pub record ')
    imports = []
    helpers = []
    functions = []
    calls = []
    count = 0
    for name, body in records:
        imports.append(f'from "types.lsrk" import {name}')
        fields = re.findall(r'  (\w+): (\w+)',body)
        args = ', '.join(f'{key}: {i+1}' for i,(key,_) in enumerate(fields))
        functions.extend([f'from "rows.lsrk" import cl_make_{name}',
                          f'from "rows.lsrk" import cl_read_{name}'])
        helpers.extend([f'pub fn cl_make_{name}() -> {name}:', '  facets no_gc',
                        f'  return {name}({args})', '',
                        f'pub fn cl_read_{name}(row: {name}) -> bool:', '  facets no_gc'])
        calls.extend(['@export_abi', f'pub fn test_cl_import_{name}() -> bool:', '  facets no_gc',
                      f'  let local={name}({args})', f'  let row=cl_make_{name}()'])
        for i,(key,_) in enumerate(fields):
            helpers.append(f'  if row.{key}!={i+1}: return false')
            calls.append(f'  if row.{key}!={i+1}: return false')
            calls.append(f'  if local.{key}!={i+1}: return false')
        helpers.extend(['  return true',''])
        calls.extend([f'  return cl_read_{name}(local)',''])
        count += len(fields)
    (work/'rows.lsrk').write_text('\n'.join(imports+['']+helpers))
    (work/'records.lsrk').write_text('\n'.join(imports+functions+['']+calls))
    return len(records),count


def portable(run,work,laser,records):
    names=re.findall(r'^pub fn (test_cl_import_\w+)\(', (work/'records.lsrk').read_text(), re.M)
    assert len(names)==records
    run(laser,'build','records.lsrk','--target=wasm32','--release','--lean',
        *[arg for name in names for arg in ('--wasm-export','laser_'+name)],log='records_wasm')
    return run('node',Path(__file__).with_name('records.js'),str(records),log='records_node').stdout

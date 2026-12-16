"""Exercise all schema layouts through immutable and mutable record loans."""
import json
import os
from pathlib import Path
import re
import subprocess


def exercise(schema, work, rust):
    dst = work/'loans'
    dst.mkdir()
    (dst/'types.lsrk').write_text(schema)
    records = dict(re.findall(r'^pub record (\w+):\n((?:\t[^\n]+\n?)+)',schema,re.M))
    src = []
    main = ['include!("binding/loans.rs");', 'fn main(){']
    for i, (name, body) in enumerate(records.items()):
        fields = [s.split(':')[0].strip() for s in body.splitlines()]
        src.append(f'''@export_abi
pub fn rc_probe_{i}(src: SlabView[{name}],edit dst: Slice[{name}]) -> bool:
	facets no_gc
	if src.len==0 or dst.len==0: return false
	dst[0]=src[0]
	return dst[0].{fields[0]}==src[0].{fields[0]}
''')
        main.append(f'    let mut a={name}::default();')
        main.extend(f'    a.{field}={j+1};' for j,field in enumerate(fields))
        main.append(f'''    let mut b=[{name}::default()];
    assert!(!rc_probe_{i}(&[],&mut b).unwrap());
    assert!(!rc_probe_{i}(&[a],&mut []).unwrap());
    assert!(rc_probe_{i}(&[a],&mut b).unwrap());''')
        main.extend(f'    assert_eq!(b[0].{field},{j+1});' for j,field in enumerate(fields))
    (dst/'loans.lsrk').write_text('from "types.lsrk" import '+', '.join(records)+'\n\n'+'\n'.join(src))
    (dst/'together.lsrk').write_text(schema+'\n'+'\n'.join(src))
    laser = os.environ['LASER']
    def run(*cmd):
        subprocess.run(cmd, cwd=dst, check=True)
    run(laser,'build','loans.lsrk','--lean','--release','--static-lib','libloans.a','--emit-abi','binding')
    run(laser,'build','together.lsrk','--lean','--release','--target=wasm32','-o','loans.wasm')
    if rust:
        probe = Path(__file__).with_name('record-loans.js')
        wasm = json.loads(subprocess.check_output(['node',probe,work]))
        assert wasm['copies']==len(records) and wasm['short']==2*len(records)
        (dst/'exercise.rs').write_text('\n'.join(main)+'\n}\n')
        run('rustc','--edition=2021','exercise.rs','-O','-Lnative=.','-lstatic=loans','-o','exercise')
        run('./exercise')
    sibling = exercise_siblings(dst, records, src, laser, wasm) if rust else None
    return dict(sibling=sibling, native_imports=len(records), joined_wasm_build=True,
                native_abi_copies=len(records) if rust else 0, short_loans=2*len(records) if rust else 0,
                wasm_execution=wasm if rust else None)


def exercise_siblings(original, records, src, laser, wasm):
    """Use the same ABI clients on a caller importing all 98 K row copiers."""
    folder = original/'siblings'/'loans'
    folder.mkdir(parents=True)
    for filename in ('types.lsrk', 'exercise.rs'):
        (folder/filename).write_bytes((original/filename).read_bytes())
    types = 'from "types.lsrk" import '+', '.join(records)+'\n'
    body = '\n'.join(src).replace('@export_abi\n','').replace('SlabView[','Slice[')
    (folder/'copies.lsrk').write_text(types+body.replace('rc_probe_', 'rc_copy_'))
    names = ', '.join(f'rc_copy_{i}' for i in range(len(records)))
    calls = [types + 'from "copies.lsrk" import ' + names]
    for i, name in enumerate(records):
        calls.append(f"""
@export_abi
pub fn rc_probe_{i}(src: Slice[{name}],edit dst: Slice[{name}]) -> bool:
	facets no_gc
	return rc_copy_{i}(src:,edit dst:)
""")
    (folder/'loans.lsrk').write_text('\n'.join(calls))
    def run(*cmd):
        subprocess.run(cmd, cwd=folder, check=True)
    run(laser,'build','loans.lsrk','--lean','--release','--static-lib','libloans.a','--emit-abi','binding')
    run('rustc','--edition=2021','exercise.rs','-O','-Lnative=.','-lstatic=loans','-o','exercise')
    run('./exercise')
    run(laser,'build','loans.lsrk','--lean','--release','--target=wasm32','-o','loans.wasm')
    observed = json.loads(subprocess.check_output(['node',Path(__file__).with_name('record-loans.js'),folder.parent]))
    assert observed==wasm and observed['fields']==sum(len(body.splitlines()) for body in records.values())
    return dict(native=len(records), wasm=observed, modules=3)

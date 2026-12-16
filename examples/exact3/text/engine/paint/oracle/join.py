"""Optional integration smoke test with every group in the current checkout."""
import csv
import json
from pathlib import Path
import sys

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/'oracle'))
from run import (run, groups, scratch, scan, retire, prepare, assemble, integrated,
                 integrate, laser, compiler_pin, rust_pin, commands)
import runtime_calls

def joint_build(order):
    # The itemizer builds its second owner separately. Include it in
    # verification if the lead has not added it to the manifest yet.
    try:
        return groups.build(run,order)
    except ValueError as ex:
        if str(ex)!="production sources missing from joined program: ['itemize/buffer.lsrk']":
            raise
    owner=root.parent/'itemize/buffer.lsrk'
    assert 'owner TeItemizeBuffer:' in owner.read_text()
    members=groups.members
    def include_owner(group,native=False):
        paths=members(group,native=native)
        if group=='itemize' and native and owner not in paths:
            paths.append(owner)
        return paths
    try:
        groups.members=include_owner
        result=groups.build(run,order)
        assert 'itemize/buffer.lsrk' in result['paths']
        result['added_owner']='itemize/buffer.lsrk'
        return result
    finally:
        groups.members=members

def main():
    report=dict(compiler_pin=compiler_pin(),rust_pin=rust_pin)
    # Run the compiler and integration independently of the crate ledger.
    with (root.parent/'GROUPS.tsv').open() as f:
        order=[row['group'] for row in csv.DictReader(f,delimiter='\t')]
    report['joined']=joint_build(order)
    source=assemble(windows=False)
    integrated()
    run(laser,'build','engine.lsrk','--lean','--target=native64','--release','--emit-abi','native')
    groups.paragraph(run)
    retire.build(run)
    scan.build(run,source)
    prepare('stock')
    report['integration']=integrate(run)
    report['paint_calls']=runtime_calls.audit(['paint'])['missing_return_refused']
    report['commands']=commands
    (scratch/'joined.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    main()

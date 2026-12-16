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

def main():
    report=dict(compiler_pin=compiler_pin(),rust_pin=rust_pin)
    # Run the compiler and integration independently of the crate ledger.
    with (root.parent/'GROUPS.tsv').open() as f:
        order=[row['group'] for row in csv.DictReader(f,delimiter='\t')]
    report['joined']=groups.build(run,order)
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

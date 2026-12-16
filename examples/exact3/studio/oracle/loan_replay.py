"""No Cargo, live host or generator. Run in kmutate's working copy."""
from pathlib import Path
import os, re, subprocess, sys, tempfile
from join import join

def cases(full):
    names=['carrier','carrier-vectors']
    if full:
        names+=['replay','vectors','cases','private','extra','integrated']
    return ['oracle/'+x+'.lsrk' for x in names]

def inputs():
    paths=['order','vendor/order','vendor/base/SNAPSHOT','oracle/loan_replay.py','oracle/join.py']
    for order in ['order','vendor/order']:
        paths+=Path(order).read_text().splitlines()
    return sorted(paths+cases(True))

def replay(full):
    tests='\n'.join(Path(name).read_text() for name in cases(full))
    names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    assert len(names)==len(set(names)) and names
    body=''.join(f'\tif not {fn}(): return {i}\n' for i,fn in enumerate(names,1))
    with tempfile.TemporaryDirectory(dir=os.environ.get('CARGO_TARGET_DIR')) as scratch:
        src=Path(scratch)/'loans.lsrk'
        src.write_text(join()+'\n'+tests+'\npub fn check_loans() -> u32:\n'+body+'\treturn 0\n')
        value=int(subprocess.check_output([os.environ['LASER'],'run',src,'--entry','check_loans']))
        if value:
            print(names[value-1])
            sys.exit(1)

if __name__=='__main__':
    assert sys.argv[1:] in [[],['--full']]
    replay(bool(sys.argv[1:]))

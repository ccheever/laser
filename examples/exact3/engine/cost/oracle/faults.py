"""Replay every test that transitively uses the selected module in this copy."""
from pathlib import Path
import os, re, runpy, subprocess, sys, tempfile

def names(text):
    return re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', text)

def closure(todo):
    found=set()
    while todo:
        key=todo.pop()
        if key not in found:
            found.add(key)
            todo.extend(deps[key])
    return found

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    dst=Path(folder)
    os.environ['EC_DIR']=folder
    modules=Path('modules').read_text().split()
    k=''.join(line for f in modules for line in Path(f).read_text().splitlines(True) if not line.startswith('from '))
    (dst/'cost.lsrk').write_text(k)
    runpy.run_path('oracle/replay.py')
    source=(dst/'replay.lsrk').read_text().replace('@export_abi\n','')
    assert len(names(source))==len(set(names(source))), 'duplicate declaration'
    parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum|owner) )',source)
    defs={names(x)[0]:x for x in parts if names(x)}
    deps={n:set(re.findall(r'\b\w+\b',x)) & defs.keys() for n,x in defs.items()}
    module=set(names(Path(sys.argv[1]).read_text()))
    tests=[n for n in defs if n.startswith('test_ec_') and closure([n]) & module]
    assert tests
    keep=closure(tests.copy())
    trial=dst/'fault.lsrk'
    trial.write_text('\n'.join(x for n,x in defs.items() if n in keep))
    wasm=dst/'fault.wasm'
    subprocess.run([os.environ['LASER'],'build',trial,'--target=wasm32','--release','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=8)
    if sys.argv[1]=='text.lsrk':
        # Returning the same refusal after traversing an arbitrarily long
        # list is observable in Pilot via fuel. Keep this test independent
        # of machine-specific timeouts.
        credit=dst/'credit.lsrk'
        required=closure(['ec_bodies'])
        credit.write_text('\n'.join(v for k,v in defs.items() if k in required)+'''
pub fn test_ec_stop_after_short_write() -> bool:
	var d: FixedArray[u8, 2]=fixed_new()
	return ec_bodies(n: 1000000, mode: 0, edit dst: d.as_mut_slice())==EC_SHORT
''')
        subprocess.run([os.environ['LASER'],'test',credit],check=True)

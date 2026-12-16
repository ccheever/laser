"""Replay every test that transitively uses the selected module in this copy."""
from pathlib import Path
import os, re, runpy, subprocess, sys, tempfile

from sweeps import graph, selection

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    dst=Path(folder)
    os.environ['EC_DIR']=folder
    modules=Path('modules').read_text().split()
    k=''.join(line for f in modules for line in Path(f).read_text().splitlines(True) if not line.startswith('from '))
    (dst/'cost.lsrk').write_text(k)
    runpy.run_path('oracle/replay.py')
    source=(dst/'replay.lsrk').read_text().replace('@export_abi\n','')
    name=sys.argv[1]
    defs,deps,closure,tests=selection(source,name)
    fast='--fast' in sys.argv
    if fast:
        # Exercise the modified declaration directly when possible. The
        # full trial retains all transitive tests including these cases.
        prior=graph(Path(os.environ['EC_ORIGINAL']).read_text())[0]
        # The last declaration can have the next file's leading comments
        # attached in the joined copy. Compare the individual file instead.
        current=graph(Path(name).read_text())[0]
        changed={n for n,v in prior.items() if current.get(n)!=v}
        targets=changed or set(prior)
        direct=[n for n in tests if deps[n] & targets]
        if not direct:
            direct=[n for n in tests if closure([n]) & targets]
        if not direct: sys.exit(0)
        tests=direct
    keep=closure(tests.copy())
    trial=dst/'fault.lsrk'
    trial.write_text('\n'.join(x for n,x in defs.items() if n in keep))
    wasm=dst/'fault.wasm'
    subprocess.run([os.environ['LASER'],'build',trial,'--target=wasm32','--release','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.js',wasm],check=True,timeout=8)
    if not fast and name=='text.lsrk':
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

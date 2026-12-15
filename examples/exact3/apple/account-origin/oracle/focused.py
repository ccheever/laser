"""Build a mutant from its own copy, including the relevant Rust answers."""
import os, re, sys, tempfile, subprocess, json
from pathlib import Path
from join import join

name=sys.argv[1]
prefixes=dict(host=('activation_',), startup=('startup_',), view=('view_',),
              wait=('wait_',), carrier=('encode_', 'decode_'),
              ffi=('lossy_', 'response_', 'sheet_'), launch=('write_', 'record_'))
unit=Path(name+'.lsrk').read_text()
if name=='launch':
    parts=[join(Path.cwd(),False),Path('oracle/private.lsrk').read_text()]
else:
    parts=[unit]
    if name in ('host','startup','view','wait'):
        parts.append(Path('oracle/'+name+'.lsrk').read_text())
    if name in ('view','carrier','ffi'):
        # Select the same whole declarations as the main linker.
        source=join(Path.cwd(),False)
        for block in re.split(r'(?m)(?=^(?:pub )?(?:fn|const) )',source):
            if re.match(r'(?:pub )?(?:fn|const) (?:gr_HEX|gr_NONE|gr_put|gr_number|base_scalar|base_validate|gr_utf8)\b',block):
                parts.append(block.split('\n@export_abi')[0])
    if name in ('carrier','ffi'):
        tests=Path('oracle/private.lsrk').read_text()
        tests=re.split(r'(?m)(?=^(?:pub )?fn )',tests)
        chosen=('gate','queue','queue_wrapping','full','http','land') if name=='carrier' else ('ffi','prepare')
        for block in tests:
            if block.startswith(tuple('pub fn test_ao_'+t+'(' for t in chosen)):
                parts.append(block)
vectors=Path('oracle/vectors.txt').read_text().split('pub fn test_ao_')
selected=['pub fn test_ao_'+v for v in vectors if v.startswith(prefixes[name])]
assert selected
source='\n'.join(parts+selected)
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    Path(tmp,'unit.lsrk').write_text(source)
    p=subprocess.run([os.environ['LASER'],'test','unit.lsrk','--json'],cwd=tmp,stdout=subprocess.PIPE,text=True)
    print(p.stdout)
    p.check_returncode()
    data=json.loads(p.stdout)
    assert data['ok'] and data['passed']>=len(selected) and len(data['arms'])==3

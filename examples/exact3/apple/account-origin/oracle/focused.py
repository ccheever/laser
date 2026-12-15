"""Replay independent state tables without unrelated Unicode tables."""
import os,sys,tempfile,subprocess
from pathlib import Path

with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    name=sys.argv[1]
    parts=[Path(name+'.lsrk').read_text(),Path('oracle/'+name+'.lsrk').read_text()]
    if name=='view':
        import re
        from join import join
        source=join(Path.cwd(),False)
        for block in re.split(r'(?m)(?=^(?:pub )?(?:fn|const) )',source):
            if re.match(r'(?:pub )?(?:fn|const) (?:gr_HEX|gr_NONE|gr_put|gr_number|base_scalar|base_validate)\b',block):
                parts.append(block.split('\n@export_abi')[0])
    blocks=Path('oracle/vectors.txt').read_text().split('pub fn test_ao_')
    for block in blocks:
        if block.startswith(dict(host='activation_',startup='startup_',view='view_')[name]):
            parts.append('pub fn test_ao_'+block)
    Path(tmp,'unit.lsrk').write_text('\n'.join(parts))
    subprocess.run([os.environ['LASER'],'test','unit.lsrk','--json'],cwd=tmp,check=True)

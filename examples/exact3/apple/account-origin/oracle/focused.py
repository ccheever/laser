"""Replay independent state tables without unrelated Unicode tables."""
import os,sys,tempfile,subprocess
from pathlib import Path

with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    name=sys.argv[1]
    parts=[Path(name+'.lsrk').read_text(),Path('oracle/'+name+'.lsrk').read_text()]
    blocks=Path('oracle/vectors.txt').read_text().split('pub fn test_ao_')
    for block in blocks:
        if block.startswith(dict(host='activation_',startup='startup_',view='view_')[name]):
            parts.append('pub fn test_ao_'+block)
    Path(tmp,'unit.lsrk').write_text('\n'.join(parts))
    subprocess.run([os.environ['LASER'],'test','unit.lsrk','--json'],cwd=tmp,check=True)

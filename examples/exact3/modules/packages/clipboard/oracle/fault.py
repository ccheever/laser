"""Execute the committed differential corpus inside kmutate's private copy."""
import os,re,subprocess
from pathlib import Path
from replay import replay
import json
body='\n'.join(Path(x+'.lsrk').read_text() for x in Path('order').read_text().split())
body=re.sub('^from .*','',body,flags=re.M)
vectors=list(replay([json.loads(x) for x in Path('oracle/vectors.jsonl').read_text().splitlines()]))
suite=Path('oracle/track_test.lsrk').read_text()+'\n'+'\n'.join(vectors)+'\n'+Path('oracle/private.lsrk').read_text()
Path('fault.lsrk').write_text((body+'\n'+suite.replace('pub fn test_', '@export_abi\npub fn test_')).expandtabs(2))
subprocess.run([os.environ['LASER'],'build','fault.lsrk','--lean','--dev','--target=wasm32',
                '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o','test.wasm'],check=True)
assert int(subprocess.check_output(['node','oracle/wasm.js'],timeout=12))==suite.count('pub fn test_')>0

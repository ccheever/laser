"""Replay committed differential and private cases inside a kmutate copy."""
import json, os, subprocess
from pathlib import Path
from wasm import replay_wasm

def wire(x):
    return json.dumps(x,ensure_ascii=False,separators=(',',':'))

def pack(x):
    return x.to_bytes(4,'little') if isinstance(x,int) else pack(len(x.encode()))+x.encode()

def run(name,args):
    subprocess.run(args,check=True)

src='\n'.join(line for p in Path("order").read_text().split() for line in Path(p+'.lsrk').read_text().split('\n') if not line.startswith("from "))
private=Path('oracle/private.lsrk').read_text().replace('pub fn test_', 'fn test_')
src+='\n'+private+'\n@export_abi\npub fn bg_private() -> u32:\n\tfacets fuel\n'
for fn in private.split('fn test_')[1:]:
    src+='\tif not test_'+fn.split('(')[0]+'(): return 1\n'
src+='\treturn 0\n'
Path('background.lsrk').write_text(src)
rows=[json.loads(line) for line in Path('oracle/vectors.jsonl').read_text().split('\n') if line]
replay_wasm(Path.cwd(),rows,wire,pack,os.environ['LASER'],run)

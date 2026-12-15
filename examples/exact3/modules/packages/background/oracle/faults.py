"""Replay committed differential and private cases inside a kmutate copy."""
import json, os, subprocess
from pathlib import Path
from wasm import replay_wasm

def wire(x):
    return json.dumps(x,ensure_ascii=False,separators=(',',':'))

def pack(x):
    return x.to_bytes(4,'little') if isinstance(x,int) else pack(len(x.encode()))+x.encode()

def run(name,args):
    # A mutated cursor can stop advancing. Bound only the Node replay.
    if name=='node':
        # A version manager can leave a child running if only its shim dies.
        binary=subprocess.check_output(['node','-p','process.execPath'],text=True).strip()
        args=[binary,*args[1:]]
    try:
        subprocess.run(args,check=True,timeout=15 if name=='node' else None)
    except subprocess.TimeoutExpired:
        root=Path.cwd()
        if 'KMUTATE_ROOT' in os.environ and 'TMPDIR' in os.environ:
            # Keep the exact mutated sources for inspection after kmutate cleanup.
            import tempfile, shutil
            out=Path(tempfile.mkdtemp(prefix='stalled-'))
            for unit in root.glob('*.lsrk'):
                if unit.name!='background.lsrk':
                    shutil.copyfile(unit,out/unit.name)
        raise

from module import joined
src=joined()
private=Path('oracle/private.lsrk').read_text().replace('pub fn test_', 'fn test_')
src+='\n'+private+'\n@export_abi\npub fn bg_private() -> u32:\n\tfacets fuel\n'
for fn in private.split('fn test_')[1:]:
    src+='\tif not test_'+fn.split('(')[0]+'(): return 1\n'
src+='\treturn 0\n'
Path('background.lsrk').write_text(src)
rows=[json.loads(line) for line in Path('oracle/vectors.jsonl').read_text().split('\n') if line]
replay_wasm(Path.cwd(),rows,wire,pack,os.environ['LASER'],run,profile='--dev')

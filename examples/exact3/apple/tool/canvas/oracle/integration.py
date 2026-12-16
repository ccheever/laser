from adapter.overlay import suite
from check import rust, work, root
import json
from pathlib import Path
import os
import hashlib


def integrate():
    files=sorted(Path('oracle/adapter').glob('*.*'))
    record={'compiler_pin':os.environ['K_PIN'],'rust_pin':os.environ['EXACT3_PIN'],
            'source_sha256':hashlib.sha256((work/'canvas.lsrk').read_bytes()).hexdigest(),
            'adapter_sha256':hashlib.sha256(b''.join(p.read_bytes() for p in files)).hexdigest(),
            'commands':suite(work,rust,root)}
    Path('integration.json').write_text(json.dumps(record, indent=2)+'\n')
    return record


if __name__=='__main__':
    integrate()

from loans import suite
from pathlib import Path

def private():
    return ''.join(Path('oracle',n+'.lsrk').read_text().expandtabs(2) for n in ('refusal','units')) + suite()

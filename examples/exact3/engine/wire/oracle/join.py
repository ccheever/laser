"""Assemble the same module for checks and mutation runs, without the Rust tree."""
import re,sys
from pathlib import Path

def joined(manifest):
    files=Path(manifest).read_text().split()
    parts=[]
    for path in files:
        src=Path(path).read_text()
        parts.append(re.sub(r'^from .+$','',src,flags=re.M).replace("pub record ", "record "))
    return '\n'.join(parts)

if __name__=='__main__':
    print(joined(sys.argv[1] if len(sys.argv)>1 else 'oracle/sources'))

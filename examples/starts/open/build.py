#!/usr/bin/env python3
"""Usage: python3 -B build.py source.src /absolute/path/output.o"""
import sys
from pathlib import Path
from native import build
from lang import Error

def main():
    if len(sys.argv)!=3: raise Error('usage: python3 -B build.py source.src output.o')
    source=Path(sys.argv[1]); dest=Path(sys.argv[2])
    if source.resolve()==dest.resolve(): raise Error('output would overwrite source')
    build(source,dest)
    print('built '+str(dest))
if __name__=='__main__':
    try: main()
    except (Error,OSError,ValueError) as e: print('error: '+str(e),file=sys.stderr); sys.exit(1)

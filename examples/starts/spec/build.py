#!/usr/bin/env python3
"""Compile Rill source to an ordinary Darwin ARM64 relocatable object."""
import sys, os, tempfile
from lang import compile_object, Error

def main():
    if len(sys.argv)!=3: raise Error('usage: python3 -B build.py input.src /absolute/output.o')
    src,out=sys.argv[1:]
    if not os.path.isabs(out): raise Error('output path must be absolute')
    # Never publish a partial or stale output on failure.
    if os.path.exists(out): raise Error('output already exists; choose a fresh destination')
    with tempfile.TemporaryDirectory(prefix='rill-build-') as td:
        tmp=os.path.join(td,'out.o'); fs=compile_object(open(src).read(),tmp)
        os.replace(tmp,out)
    print('compiled '+', '.join(fs)+'; frames '+', '.join('%s=%d'%(n,f['frame']) for n,f in fs.items()))
if __name__=='__main__':
    try: main()
    except (Error,OSError,RecursionError) as e: print('build: '+str(e),file=sys.stderr); sys.exit(1)

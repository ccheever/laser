#!/usr/bin/env python3
"""Public compiler interface; all intermediates live in a temporary directory."""
import os
import pathlib
import subprocess
import sys
import tempfile
from compiler import compile_text, Error

def build(source, output, assembly=None):
    text = pathlib.Path(source).read_text()
    program, asm = compile_text(text)
    with tempfile.TemporaryDirectory(prefix='loom-', dir='/private/tmp') as d:
        s = pathlib.Path(d)/'module.s'; o = pathlib.Path(d)/'module.o'
        s.write_text(asm)
        r = subprocess.run(['clang','-arch','arm64','-c',str(s),'-o',str(o)],capture_output=True,text=True)
        if r.returncode: raise Error('assembler refused generated code:\n'+r.stderr)
        # Copy only after every verification and assembly check has succeeded.
        data = o.read_bytes()
        pathlib.Path(output).write_bytes(data)
    if assembly: pathlib.Path(assembly).write_text(asm)
    return program

def main():
    if len(sys.argv) not in (3,5) or (len(sys.argv)==5 and sys.argv[3]!='--asm'):
        raise Error('usage: python3 -B build.py source.src /absolute/output.o [--asm output.s]')
    p = build(sys.argv[1],sys.argv[2],sys.argv[4] if len(sys.argv)==5 else None)
    print('compiled '+', '.join(f'{f.name} (frame {f.frame} B)' for f in p.fs.values()))

if __name__ == '__main__':
    try: main()
    except (Error,OSError,UnicodeError,RecursionError) as e:
        print('build: '+str(e),file=sys.stderr); sys.exit(1)

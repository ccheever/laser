#!/usr/bin/env python3
import sys
from lang import Error
from evidence import verify
if __name__=='__main__':
    try:
        if len(sys.argv)!=3: raise Error('usage: python3 -B check.py source.src linked-executable')
        fs,n=verify(open(sys.argv[1]).read(),sys.argv[2])
        print('PASS: %d exact code bytes; %d specifications; source/compiler identity and direct call destinations checked.'%(n,len(fs)))
        print('This is code correspondence plus checked borrow/placement rules, not a proof of algorithm correctness or host storage validity.')
    except (Error,OSError,ValueError,UnicodeError,RecursionError) as e:
        print('check: '+str(e),file=sys.stderr); sys.exit(1)

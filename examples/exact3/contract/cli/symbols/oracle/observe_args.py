#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
assert sys.argv[1]=='symbols'
with (Path(os.environ['SYMBOL_CAPTURE'])/'argv').open('a') as output:
    print(json.dumps(sys.argv[2:]),file=output)
program=Path(sys.argv[0]).with_suffix('.case-original')
os.execv(program,sys.argv)

#!/usr/bin/env python3
"""Redirect only Cargo's final test target to a disposable sibling module."""
import os,sys
from pathlib import Path
args=sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_apple_tool' and any(arg.endswith('tool/src/lib.rs') or arg=='src/lib.rs' for arg in args):
    src=next(i for i,arg in enumerate(args) if arg.endswith('tool/src/lib.rs') or arg=='src/lib.rs')
    work=Path(os.environ['ORIGIN_WORK'])
    linked=os.getenv('ORIGIN_LINK')
    args[src]=str(work/('linked' if linked else 'overlay')/'apple/tool/src/lib.rs')
    if linked: args.extend(['-L',f'native={work}'])
    (work/'redirected').write_text(args[src])
os.execv(args[0],args)

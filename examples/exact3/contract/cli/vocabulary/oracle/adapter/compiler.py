#!/usr/bin/env python3
"""Supply prebuilt bindings without changing the workspace lockfile."""
import os
import sys
from pathlib import Path

args = sys.argv[1:]
work = Path(os.environ['VOCAB_WORK'])
if '--crate-name' in args:
    args.extend(['-L', 'dependency='+str(work)])
    contract = args[args.index('--crate-name')+1] == 'contract'
    if contract:
        args.extend(['-L','native='+str(work/'turn'),'--extern','vocab_turn='+str(work/'libvocab_turn.rlib'),'-L','native='+str(work),'--extern', 'vocab_k='+str(work / 'libvocab_k.rlib')])
os.execvp(args[0], args)

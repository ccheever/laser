#!/usr/bin/env python3
"""Build local packages serially with cold package outputs and warm dependencies.
Usage, repository root:
  python3 showcase/checking/build-chain.py validator-lz4 validator-lz4w ...
Uses measure.py; stops at the first actual build failure. Never downloads.
Before inline, missing route-b inputs are regenerated with guarded Lake calls;
inline outputs are then removed for the cold default build.
The full lexer chain (after validator) is:
validator-s4homes validator-s4shape validator-s4v2r validator-inline
validator-promote validator-clean validator-tune validator-shape
validator-dscan validator-layout
"""
import subprocess,sys
from pathlib import Path

def main():
    root=Path(__file__).resolve().parents[2]
    for package in sys.argv[1:]:
        if package=='validator-inline' and not (root/'validator-shape/raw/shape/shaped.bin').exists():
            rc=subprocess.call([sys.executable,str(root/'showcase/checking/regenerate.py')],cwd=root)
            if rc: return rc
        rc=subprocess.call([sys.executable,str(root/'showcase/checking/measure.py'),
                            'build-'+package,package,'--cold','--','lake','--no-cache','build'],cwd=root)
        if rc:
            return rc
    return 0

if __name__=='__main__': sys.exit(main())

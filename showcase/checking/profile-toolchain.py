#!/usr/bin/env python3
"""Replay toolchain imports even if a project's own oleans are not yet built.
Usage: python3 showcase/checking/profile-toolchain.py layout validator-layout Layout.Dscan.Integration.Axioms --seconds 70
Run imports.py first. Uses the local source-import scan's external roots,
verifies each is installed in the package's pinned toolchain, then loads only
those toolchain modules into the replay profiler. No project theorem is loaded.
"""
import argparse,json,subprocess,sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('prefix');p.add_argument('package');p.add_argument('target');p.add_argument('--seconds',type=float,default=70)
    a=p.parse_args();raw=ROOT/'raw/cc0'
    scan=json.loads((raw/'source-closures.json').read_text())[a.target]
    roots=scan['external_modules']
    toolchain=(ROOT/a.package/'lean-toolchain').read_text().strip().replace('/','--').replace(':','---')
    lib=Path.home()/'.elan/toolchains'/toolchain/'lib/lean'
    missing=[n for n in roots if not (lib/Path(*n.split('.'))).with_suffix('.olean').exists()]
    if missing:raise SystemExit('unresolved external imports: '+repr(missing))
    path=raw/(a.prefix+'-toolchain-roots.txt');path.write_text('\n'.join(roots)+'\n')
    tag=a.prefix+'-libraries-source'
    cmd=[sys.executable,str(ROOT/'showcase/checking/measure.py'),tag,a.package,'--gb','90','--seconds',str(a.seconds),'--',
         'lake','env','lean','--run','../showcase/checking/ReplayProfile.lean',
         '@../raw/cc0/'+path.name,'fresh','../raw/cc0/'+tag+'.tsv']
    return subprocess.call(cmd,cwd=ROOT)

if __name__=='__main__':sys.exit(main())

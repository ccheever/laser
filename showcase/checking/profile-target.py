#!/usr/bin/env python3
"""Run a serial target profile after its package has been built.
Usage (repo root): python3 showcase/checking/profile-target.py lz4 validator-lz4w Lz4W.Headline --resume --deadline 2026-11-02T13:25:00+00:00
The prefix chooses PREFIX-image.selection in this directory. --skip-project
omits the expensive whole-project profile; image/library/fresh measurements
still run. --resume reuses successful existing measurements, never failures.
All Lean/Lake/checker commands go through measure.py and the lane guard.
"""
import argparse, datetime, json, subprocess, sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]
RAW=ROOT/'raw/cc0'

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('prefix'); p.add_argument('package'); p.add_argument('target')
    p.add_argument('--resume',action='store_true'); p.add_argument('--skip-project',action='store_true')
    p.add_argument('--deadline'); a=p.parse_args()
    def run(suffix,args,gb=32,allow_failure=False):
        tag=a.prefix+'-'+suffix; meta=RAW/(tag+'.json')
        if a.resume and meta.exists() and json.loads(meta.read_text()).get('command_rc')==0:
            return 0
        limit=[]
        if a.deadline:
            end=datetime.datetime.fromisoformat(a.deadline)
            left=(end-datetime.datetime.now(datetime.timezone.utc)).total_seconds()
            if left<=0: raise SystemExit('measurement deadline reached')
            limit=['--seconds',str(left)]
        cmd=[sys.executable,str(ROOT/'showcase/checking/measure.py'),tag,a.package,'--gb',str(gb),*limit,'--',*args]
        rc=subprocess.call(cmd,cwd=ROOT)
        if rc and not allow_failure: raise SystemExit(rc)
        return rc
    def lean(suffix,target,mode,gb=32):
        run(suffix,['lake','env','lean','--run','../showcase/checking/ReplayProfile.lean',
                    target,mode,'../raw/cc0/'+a.prefix+'-'+suffix+'.tsv'],gb)
    lean('import',a.target,'import')
    inv=RAW/(a.prefix+'-import.tsv.modules.tsv')
    libraries=[]
    for line in inv.read_text().splitlines():
        cols=line.split('\t')
        if len(cols)==2 and '/.elan/toolchains/' in cols[1]: libraries.append(cols[0])
    if not libraries: raise SystemExit('no toolchain modules in inventory')
    libfile=RAW/(a.prefix+'-toolchain.txt'); libfile.write_text('\n'.join(libraries)+'\n')
    lean('deps',a.target,'deps')
    lean('image',a.target,'select:../showcase/checking/'+a.prefix+'-image.selection')
    if not a.skip_project: lean('project',a.target,'project',90)
    lean('libraries','@../raw/cc0/'+libfile.name,'fresh',90)
    run('fresh',['lake','env','leanchecker','--fresh',a.target],90)
    run('checker-help',['lake','env','leanchecker','--help'],allow_failure=True)
    subprocess.check_call([sys.executable,str(ROOT/'showcase/checking/analyze.py')],cwd=ROOT)
    return 0

if __name__=='__main__': sys.exit(main())

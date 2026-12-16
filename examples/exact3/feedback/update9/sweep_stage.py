"""Write one crate's unmutated three-arm test input and the unit to mutate.
usage: sweep_stage.py CRATE OUTDIR   (run with cwd = examples/exact3)"""
import sys,os,json,importlib
from pathlib import Path as P
crate,out=sys.argv[1],P(sys.argv[2]).resolve()
out.mkdir(parents=True,exist_ok=True)
E=P.cwd()
if crate=='color':
    os.chdir(E/'color'); sys.path.insert(0,'oracle'); import guards
    parts=P('join').read_text().splitlines()
    parts[parts.index('platform.lsrk')]='platform_x86_64.lsrk'
    inputs=['oracle/probe.lsrk','oracle/primaries.lsrk','oracle/replay.lsrk','tests.lsrk','oracle/cases_x86_64.lsrk']
    lib=''.join(P(p).read_text() for p in parts); tail=''.join(P(p).read_text() for p in inputs)
    unit='hue.lsrk'
    def make(l): return l+guards.predicates(l)+tail
    base=lib
elif crate=='regions':
    os.chdir(E/'engine/core-regions'); sys.path.insert(0,'oracle'); import join as J
    raw=J.join(); unit='forest.lsrk'; base=raw
    def make(r): return J.replay(r)
elif crate=='web_output':
    os.chdir(E/'web/output'); sys.path.insert(0,'oracle')
    from stage import stage; from replay import tests
    base=stage(out,P('..')); suite='\n'.join(tests({})); unit='delivery.lsrk'
    def make(s): return s+'\n'+suite
utext=P(unit).read_text()
assert base.count(utext)==1,(crate,unit)
(out/'base.txt').write_text(base); (out/'unit.txt').write_text(utext)
(out/'test.lsrk').write_text(make(base))
json.dump(dict(crate=crate,unit=unit),open(out/'meta.json','w'))

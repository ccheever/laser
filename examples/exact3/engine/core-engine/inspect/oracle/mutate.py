"""One joined replay under kmutate. Only the changed suite is rebuilt."""
import os, re, sys, subprocess
from pathlib import Path as P
import replay
group=sys.argv[1]
src=P('mutant.lsrk')
cases=re.split(r'(?=@export_abi\npub fn test_ce_)',replay.tests())
files=['vendor/base/007/text.lsrk',group+'.lsrk']
if group=='place': files.insert(1,'vendor/base/007/radix.lsrk')
keys={'place':['place'], 'canonical':['image','canonical']}[group]
tests=[x for x in cases if any('fn test_ce_inspect_'+n in x for n in keys)]
assert tests
src.write_text(P(os.environ['CE_TYPES']).read_text()+'\n'+'\n'.join(P(p).read_text() for p in files)+'\n'+'\n'.join(tests))
subprocess.run([os.environ['LASER'],'build',src,'--lean','--target=wasm32','--dev','-o','test.wasm'],check=True)
subprocess.run(['node',os.environ['CE_WASM'],'test.wasm'],check=True)

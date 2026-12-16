"""One joined replay under kmutate. Only the changed suite is rebuilt.

--live adds the 96 captured application images (the whole stage).
--emit PATH writes the unmutated source and exits: sweeps.py hashes it,
so a recorded sweep names the exact program and tests it ran on."""
import os, re, sys, subprocess
from pathlib import Path as P
import replay
group=sys.argv[1]
emit='--emit' in sys.argv
src=P(sys.argv[sys.argv.index('--emit')+1] if emit else 'mutant.lsrk')
cases=re.split(r'(?=@export_abi\npub fn test_ce_)',replay.tests())
files=['vendor/base/007/text.lsrk',group+'.lsrk']
if group=='place': files.insert(1,'vendor/base/007/radix.lsrk')
if group=='development': files=[p for p in P('join.list').read_text().splitlines() if 'observe' not in p and 'digest' not in p and 'location' not in p]
if group=='compile': files.insert(1,'publication.lsrk')
if group in ('ledger','walk','subjects','loans'): files.insert(1,'runtime.lsrk')
if group=='catalog': files.insert(1,'publication.lsrk')
if group in ('styles','subjects'): files.insert(1,'selection.lsrk')
if group=='subjects': files.insert(2,'styles.lsrk')
keys={'loans':['loans'],'styles':['styles'],'ledger':['ledger'],'catalog':['catalog'],'walk':['walk'],'subjects':['subjects'],'compile':['compile'],'selection':['select','event'],'publication':['mapping','design','intern'],'runtime':['history','release','mask','tree','arms','lifecycle'],'development':['decl','keys','source'],'place':['place'], 'canonical':['image','canonical']}[group]
tests=[x for x in cases if any('fn test_ce_inspect_'+n in x for n in keys)]
if group=='subjects': tests.append(P('oracle/subjects-capacity.lsrk').read_text())
if group=='canonical' and '--live' in sys.argv: tests.append(replay.captured())
assert tests
src.write_text(P(os.environ['CE_TYPES']).read_text()+'\n'+'\n'.join(re.sub(r'^from .*$','',P(p).read_text(),flags=re.M) for p in files)+'\n'+'\n'.join(tests))
if 'runtime.lsrk' in files and 'development.lsrk' not in files:
    src.write_text(src.read_text()+'\n'+P('development.lsrk').read_text().split('@export_abi')[0])
if set(files)&{"subjects.lsrk","loans.lsrk","styles.lsrk"}:
    from providers import providers
    src.write_text(providers()+src.read_text())
if emit: sys.exit(0)
# The first failure ends the run (check=True).
subprocess.run([os.environ['LASER'],'build',src,'--lean','--target=wasm32','--dev','-o','test.wasm'],check=True)
subprocess.run(['node',os.environ['CE_WASM'],'test.wasm'],check=True,timeout=12)

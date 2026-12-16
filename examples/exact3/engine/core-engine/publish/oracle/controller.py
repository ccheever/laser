"""Controller-only stage of the mutation check, using committed answers."""
import re
from pathlib import Path as P
from run import work, run, source_code, laser
import pairs, mutations

cases=set('parents dispatch projection freeze covered native finish headers source work loans coverage commands routes displacement internals header_order header_store header_grants'.split())
tests=[]
for body in P('oracle/limits.lsrk').read_text().split('@export_abi\n')[1:]:
    if body.split('(')[0].removeprefix('fn test_ce_publish_') in cases:
        tests.append('@export_abi\n'+body)
assert len(tests)==len(cases)
source=source_code().replace('@export_abi\nfn test_scene_', 'fn probe_scene_')
vectors=pairs.tests(P('oracle/pairs.txt').read_text())
path=work/'controller.lsrk'
path.write_text(source+P('oracle/inspect.lsrk').read_text()+mutations.allocation_probes(source)+vectors+'\n'.join(tests))
result=run(laser,'test',path)
n,total=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
assert n==total==len(cases)+vectors.count('@export_abi')
print(n,'controller cases passed')

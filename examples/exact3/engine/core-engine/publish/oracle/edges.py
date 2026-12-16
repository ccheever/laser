"""Compare raw geometry and covered headers with Rust on this target."""
from run import work, abi, laser, run, source_code, P
import json, hashlib
from header_inputs import inputs
source=source_code()
assert source==(work/'publish.lsrk').read_text()
lib=work/'libedges.rlib'
args=['rustc','--edition=2021','-O','-Awarnings']
run(*args,'--crate-type=rlib','--crate-name=publish_k',abi/'publish.rs',
    '-L',abi,'-lstatic=publish','-o',lib)
source_rs,flags=inputs()
path=work/'edges.rs'
path.write_text(source_rs+P('oracle/edges.rs').read_text())
run(*args,path,'--extern','publish_k='+str(lib),*flags,'-o',work/'edges')
facts=dict(compiler=run(laser,'--version').strip(),rustc=run('rustc','--version').strip(),
           sha256=hashlib.sha256(source.encode()).hexdigest(),seeds={})
for row in run(work/'edges').splitlines():
    seed,n,equal,changed,recycled,hits,removed,resets=map(int,row.split())
    assert n>=1_000_000 and 0<equal<n and 0<recycled<changed<n
    assert 0<removed<hits<n and resets>0
    facts['seeds'][seed]=dict(per_operation=n,float_equal=equal,headers_changed=changed,recycled=recycled,lookup_hits=hits,removed=removed,resets=resets)
assert len(facts['seeds'])==2
(work/'edges.json').write_text(json.dumps(facts,indent=2)+'\n')
print(facts['seeds'])

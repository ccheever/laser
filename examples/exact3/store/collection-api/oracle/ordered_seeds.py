"""Inject the two actual work regressions used by ordered_tests.rs."""
from index import s,rows
import os,subprocess
from pathlib import Path

core='\n'.join(Path(n+'.lsrk').read_text() for n in ('vendor/base/text','types','lib','ordered','oracle/ordered'))
cases=[(int.from_bytes(b[13:17],'little'),b[17:]) for op,b in rows() if op==53]
assert [n for n,_ in cases]==[64,512,4096]
linear='''
fn ca_linear(h: Slice[u64], m: CaMap, key: u32) -> CaPlace:
	var pos=ca_place(leaf: 0, slot: 0)
	let n=m.leaves
	for i in 0..<n:
		let page=as_u32(h[m.dir+i])
		let size=as_u32(h[page])
		for j in 0..<size:
			pos.checks=pos.checks+1
			if h[page+1+j*2]==as_u64(key):
				pos.leaf=i
				pos.slot=j
				pos.found=true
				return pos
	return pos
'''
for mutation in ['linear','unsplit']:
    if mutation=='linear':
        # Only get regresses. The setup and bounded range keep binary search.
        seed=core.replace('ca_search(h:, m:, key: low','ca_linear(h:, m:, key: low')+linear
        targets=cases
    else:
        seed=core.replace('n: 129)','n: 8201)').replace('if h[p]==64:', 'if h[p]==4100:')
        targets=cases[1:]
    for n,b in targets:
        literal=''.join('\\x%02x'%x for x in b)
        seed+=f'''
pub fn test_ca_{mutation}_{n}() -> bool:
	var heap: FixedArray[u64, {max(512, n*3)}]=fixed_new()
	return ca_cost_case(size: {n}, y: b"{literal}", edit h: heap.as_mut_slice())
'''
        if mutation=='unsplit':
            seed=seed.replace('u64, 1536','u64, 8500')
    source=s/(mutation+'.lsrk')
    source.write_text(seed)
    p=subprocess.run([os.environ['LASER'],'test',source],text=True,capture_output=True)
    log=p.stdout+p.stderr
    (s/(mutation+'.log')).write_text(log)
    assert p.returncode and all(f'FAIL test_ca_{mutation}_{n}: pilot=Ok(0)' in log and
        f'arm1=`test_ca_{mutation}_{n} 0 0` arm2=`test_ca_{mutation}_{n} 0 0`' in log for n,_ in targets),log[:500]
    print(mutation,len(targets),'witnesses rejected')

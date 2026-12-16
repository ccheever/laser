from group_runner import work,rust,oracle,rustc,run,evidence
from tree import literal
import os,shutil

def order(build,replay,vectors):
    build('order')
    src=(rust/'contract/cli/src/snapshot/refresh.rs').read_text()
    original=src[src.index('            let mut remaining:'):src.index('            if reordered {')]
    body=''
    for name,code in [('original',original),('adapted',(oracle/'adapter/order.rs').read_text())]:
        body+='fn '+name+'(plan:&[u8],fields:&[Field],values:&[Item])->bool{\n'+code+'\nreordered\n}\n'
    (work/'reorder.rs').write_text(body)
    shutil.copyfile(oracle/'order.rs',work/'order.rs')
    rustc('order','permutation','-L','native=.','-l','static=order')
    data=run(2,'permutation',['./permutation'])
    vectors('order/fields',data)
    test="""from "order.lsrk" import cli_snapshot_order
pub fn test_cli_cursor_errors() -> bool:
	var used: FixedArray[u8, 1]=fixed_new()
	var c: FixedArray[u32, 2]=fixed_new()
	if cli_snapshot_order(reply: 0, edit used: used.as_mut_slice(), edit cursor: c.as_mut_slice().take_mut(1))!=0: return false
	if cli_snapshot_order(reply: 3, edit used: used.as_mut_slice(), edit cursor: c.as_mut_slice())!=0: return false
	c[0]=1
	if cli_snapshot_order(reply: 2, edit used: used.as_mut_slice(), edit cursor: c.as_mut_slice())!=0: return false
	c[0]=0
	c[1]=1
	if cli_snapshot_order(reply: 1, edit used: used.as_mut_slice(), edit cursor: c.as_mut_slice())!=0: return false
	c[1]=0
	used[0]=1
	return cli_snapshot_order(reply: 2, edit used: used.as_mut_slice(), edit cursor: c.as_mut_slice())==0
"""
    for i,line in enumerate(data.splitlines()):
        n,m,answer=line.split('\t')
        test+=f"""
pub fn test_cli_record_{i}() -> bool:
	var used: FixedArray[u8, {max(1,int(n))}]=fixed_new()
	var c: FixedArray[u32, 2]=fixed_new()
	used[0]=1
	let table={literal(bytes(map(int,m)))}
	var reply: u32=0
	for step in 0..<{len(m)+1}:
		let next=cli_snapshot_order(reply:, edit used: used.as_mut_slice().take_mut({n}), edit cursor: c.as_mut_slice())
		if next!=3: return next=={1 if answer=='true' else 2}
		reply=1+as_u32(table[c[0]*{n}+c[1]])
	return false
"""
    replay('order',test)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    assert int(run(2,'generated_permutation',['./permutation',str(limit)]))==limit
    evidence['rungs']['2'][-1].update(cases=limit,seed=493)

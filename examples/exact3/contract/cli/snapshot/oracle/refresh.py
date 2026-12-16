import shutil
from group_runner import rustc,run,oracle,rust,work
from tree import literal

def refresh(replay,vectors):
    src=(rust/'contract/cli/src/snapshot/tests.rs').read_text()
    (work/'widget.rs').write_text(src[src.index('fn widget('):src.index('#[test]')])
    shutil.copyfile(oracle/'refresh.rs',work/'refresh.rs')
    rustc('refresh','replies',deps=('exact_data_seam','exact_plan','serde_json'))
    data=run(2,'replies',['./replies'])
    vectors('refresh/replies',data)
    program='from "refresh.lsrk" import cli_snapshot_refresh_action, cli_snapshot_refresh_error, cli_snapshot_refresh_room\n'
    for i,row in enumerate(data.splitlines()):
        tag,token,discard,msg=row.split('\t')
        if msg=='-': msg=''
        why=''
        if tag=='0':
            action=1
            if msg: why=msg.split('refresh `refreshCard` ')[1].split('; repair')[0]
        elif discard=='true': action=2
        elif 'unknown refresh' in msg: action=3
        elif msg:
            action=4
            why=msg.split('failed at bake: ')[1].split('; repair')[0]
        else: action=0
        program+=f"""pub fn test_cli_refresh_{i}() -> bool:
	let op=cli_snapshot_refresh_action(answer: {tag}, continuation: {token})
	if op!={action}: return false
"""
        if msg:
            size=len(msg.encode())
            args=f'action: op, kind: b"next-trains", name: b"refreshCard", why: {literal(why.encode())}'
            program+=f"""	var dst: FixedArray[u8, {size}]=fixed_new()
	if cli_snapshot_refresh_error({args}, edit dst: dst.as_mut_slice().take_mut({size-1}))!=-1: return false
	if dst[0]!=0: return false
	if cli_snapshot_refresh_error({args}, edit dst: dst.as_mut_slice())!={size}: return false
	return dst.as_slice().eq_at(0,{literal(msg.encode())})
"""
        else: program+='\treturn true\n'
    program+="""
pub fn test_cli_refresh_width() -> bool:
	if cli_snapshot_refresh_room(need: 4294967296, capacity: 4294967295)!=-3: return false
	if cli_snapshot_refresh_room(need: 4294967295, capacity: 4294967294)!=-1: return false
	return cli_snapshot_refresh_room(need: 4294967295, capacity: 4294967295)==0

pub fn test_cli_invalid_reply() -> bool:
	var dst: FixedArray[u8, 4]=fixed_new()
	if cli_snapshot_refresh_action(answer: 9, continuation: true)!=5: return false
	if cli_snapshot_refresh_action(answer: 8, continuation: true)!=0: return false
	return cli_snapshot_refresh_error(action: 0, kind: b"", name: b"", why: b"", edit dst: dst.as_mut_slice())==-2
"""
    replay('refresh',program)

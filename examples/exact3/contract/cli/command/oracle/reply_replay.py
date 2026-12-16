import json,shutil
from group_runner import oracle,work,rustc,run,evidence

def replies(build,replay,vectors,literal,limit=1000000):
    build('ts_reply')
    shutil.copy(oracle/'ts_reply/cases.rs',work/'replies.rs')
    rustc('replies','replies','-Lnative=.','-lstatic=ts_reply',deps=('serde_json',))
    rows=run(2,'reply_rows',['./replies'])
    vectors('ts_reply',rows)
    code='from "ts_reply.lsrk" import cli_command_ts_reply\n'
    for i,line in enumerate(rows.splitlines()):
        raw,expected=json.loads(line)
        code+=f'''pub fn test_cli_reply_{i}() -> bool:
	var dst: FixedArray[u8,{max(1,len(raw))}]=fixed_new()
	var ends: FixedArray[u32,3]=fixed_new()
	let n=cli_command_ts_reply(raw: {literal(bytes(raw))}, edit dst: dst.as_mut_slice(), edit ends: ends.as_mut_slice())
	return n=={len(expected) if expected is not None else -2}'''
        if expected:
            joined=''.join(expected).encode()
            code+=f' and dst.as_slice().eq_at(0,{literal(joined)})'
            for j in range(min(len(expected),3)):
                code+=f' and ends[{j}]=={len("".join(expected[:j+1]).encode())}'
        code+='\n'
    replay('ts_reply',code+(oracle/'ts_reply/tests.in').read_text())
    text=run(2,'reply_generated',['./replies',str(limit)])
    count,accepted=map(int,text.split())
    assert count==limit and 0<accepted<count
    evidence['rungs']['2'][-1].update(cases=count,accepted=accepted)

import json,shutil
from group_runner import oracle,work,rustc,run,evidence

def requests(build,replay,vectors,literal,limit=1000000):
    build('ts_request')
    shutil.copy(oracle/'ts_request/cases.rs',work/'requests.rs')
    rustc('requests','requests','-Lnative=.','-lstatic=ts_request',deps=('serde_json','exact_plan'))
    rows=run(2,'request_rows',['./requests'])
    vectors('ts_request',rows)
    code='from "ts_request.lsrk" import cli_command_ts_request\n'
    def lit(s):return literal((s or '').encode())
    for i,line in enumerate(rows.splitlines()):
        d,t,p,dev,skip,raw,ends,blocked,exp=json.loads(line)
        n=len(exp.encode())
        code+=f'pub fn test_cli_request_{i}() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n'
        for array,items in [('ends',ends),('blocked',blocked)]:
            code+=f'\tvar {array}: FixedArray[u32,{max(1,len(items))}]=fixed_new()\n'
            for j,v in enumerate(items): code+=f'\t{array}[{j}]={v}\n'
        call=f'cli_command_ts_request(dir: {lit(d)}, types: {lit(t)}, dep: {lit(p)}, names: {lit(raw)}, ends: ends.as_slice().take({len(ends)}), blocked: blocked.as_slice().take({len(blocked)}), has_dep: {str(p is not None).lower()}, dev: {str(dev).lower()}, skip: {str(skip).lower()}, edit dst: dst.as_mut_slice()'
        code+=f'\tif {call})!={n} or not dst.as_slice().eq_at(0,{lit(exp)}): return false\n'
        code+=f'\tfor cut in 0..<{n}:\n\t\tif {call}.take_mut(cut))!=-1: return false\n'
        code+='\treturn true\n'
    replay('ts_request',code+(oracle/'ts_request/tests.in').read_text())
    text=run(2,'request_generated',['./requests',str(limit)])
    count,word=text.split()
    assert int(count)==limit and word=='matched'
    evidence['rungs']['2'][-1]['cases']=int(count)

import json,re
from group_runner import oracle,work,run,rustc,rust,target


def trace(n,args,steps,flags):
    # Traces are command-private tests of callbacks and first refusal.
    code=f'''pub fn test_cli_build_trace_{n}() -> bool:
	var ticket: FixedArray[u32,10]=fixed_new()
	var log: FixedArray[i64,80]=fixed_new()
'''
    mode=flags
    for i,(op,value) in enumerate(steps+[(45,0),(0,0)]):
        code+=f'''	if cli_build_step(args: {args}, session: 7, generation: 8, history: log.as_slice().take({5*i}), edit ticket: ticket.as_mut_slice())!=0: return false
	if ticket[0]!=7 or ticket[1]!=8 or ticket[2]!={i} or ticket[3]!={op} or ticket[5]!={mode}: return false
'''
        if value==1: mode|={34:128,35:64,36:512,38:256}[op]
        for j,x in enumerate([7,8,i,value,op]):
            code+=f'\tlog[{5*i+j}]={x}\n'
    refused=next((op for op,v in steps if v<0),0)
    if steps==[(35,1)]: refused=35
    return code+f'\treturn ticket[8]=={refused} and ticket[9]=={int(bool(refused))}\n'


def flow(build,replay,vectors,literal,packed,src,deps):
    build('build_flow')
    tests=(src.parent/'tests/it/build_warnings.rs').read_text()
    source=re.search(r'    let source = (".*");',tests)[1]
    (work/'flow.rs').write_text('const SOURCE:&str='+source+';\n'+(oracle/'build_flow/cases.rs').read_text())
    rustc('flow','flow_cases','-L','native=.','-l','static=build_flow',deps=('serde_json',))
    rows=run(2,'flow_rows',['./flow_cases',target/'release/contract'],EXACT_ROOT=rust)
    vectors('build_flow',rows)
    code='from "build_flow.lsrk" import cli_build_step, cli_build_report\n'
    for i,line in enumerate(rows.splitlines()):
        errors,warnings,only,result=json.loads(line)
        size=len(result.encode())
        code+=f'''pub fn test_cli_build_report_{i}() -> bool:
	var dst: FixedArray[u8,{size}]=fixed_new()
	let n=cli_build_report(errors: {literal(errors.encode())}, warnings: {literal(warnings.encode())}, errors_only: {str(only).lower()}, edit dst: dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(result.encode())})
'''
    traces=[
        ('a', [32,34,35,39]),
        ('a --stdin', [30,31,32,35,39]),
        ('a --stdin-as b --target ios -o c', [30,31,32,33,35,36,39,40]),
        ('a --entry x -o b', [(35,1)]),
        ('a --entry x -o b', [35,42,43,44]),
        ('a --entry x -o b --errors-only', [35,42,44]),
        ('a', [32,(34,1),35,(36,1),(38,1),39,41]),
        ('a', [32,(34,1),35,(36,1),38,39]),
        ('a', [32,34,(35,1),(36,1),37,39]),
        ('a -o o', [32,(34,1),(35,1),(36,1),37,(38,1),39,40]),
        ('a -o o', [32,34,(35,1),(36,1),(37,-1)]),
        ('a', [(32,-1)]),
        ('a --stdin', [(30,-1)]),
        ('a --entry x -o b', [35,(42,-1)])]
    for n,(args,steps) in enumerate(traces):
        flags=(8 if '--stdin' in args else 0) | (2 if '--errors-only' in args else 0)
        code+=trace(n,packed(args.split()),[(s,0) if type(s)==int else s for s in steps],flags)
    replay('build_flow',code+(oracle/'build_flow/tests.in').read_text())

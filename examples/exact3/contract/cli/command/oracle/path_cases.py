import json
from group_runner import oracle,work,run,rustc


def candidates(build,replay,vectors,literal,src):
    build('ts_path')
    code=(src/'build/ts.rs').read_text()
    fn=code[code.index('fn driver()'):code.index('pub(super) fn build(')]
    (work/'ts_path.rs').write_text((oracle/'ts_path/path.rs').read_text()+fn)
    cases=[[tools,xdg,home,user] for tools in [None,'','tools','tools/','δ']
           for xdg in [None,'','cache','cache/'] for home,user in
           [(None,None),(None,'p'),('','p'),('h','p'),('h/',None)]]
    (work/'paths.json').write_text(json.dumps(cases))
    rustc('ts_path','path_cases',deps=('serde_json',))
    dest=work/'test-paths'
    dest.mkdir(exist_ok=True)
    rows=run(2,'path_rows',['../path_cases'],cwd=dest)
    vectors('ts_path',rows)
    code='from "ts_path.lsrk" import cli_command_ts_path\n'
    for i,row in enumerate(rows.splitlines()):
        args,result=json.loads(row)
        t,x,h,p=[literal((a or '').encode()) for a in args]
        params=f'tools: {t}, xdg: {x}, home: {h}, profile: {p}, has_xdg: {str(args[1] is not None).lower()}, has_home: {str(args[2] is not None).lower()}, has_profile: {str(args[3] is not None).lower()}'
        code+=f'pub fn test_cli_ts_path_{i}() -> bool:\n\tvar dst: FixedArray[u8,64]=fixed_new()\n'
        if result is None:
            code+=f'\treturn cli_command_ts_path({params}, edit dst: dst.as_mut_slice())==-2\n'
        else:
            n=len(result.encode())
            code+=f'''	if cli_command_ts_path({params}, edit dst: dst.as_mut_slice().take_mut({n-1}))!=-1: return false
	let n=cli_command_ts_path({params}, edit dst: dst.as_mut_slice().take_mut({n}))
	return n=={n} and dst.as_slice().eq_at(0,{literal(result.encode())})
'''
    replay('ts_path',code)

import json,re
from group_runner import oracle, rustc, run, work, evidence, rust


def ts(build,replay,vectors,literal,src,deps):
    build('ts')
    fixture=(src.parent/'tests/it/build_refusals.rs').read_text()
    payloads=re.findall('49424330[0-9a-f]+',fixture)
    assert len(payloads)==3
    cases=[(n,'') for n in range(6)]
    cases.extend((3,value) for value in payloads+['0','+0','0+','GG','ø','\n\x00','4942433002',
                 '004243300200','494243300200','494243300200FF','494243300002','49424330ffff',
                 '494243300000','494243300a00','49424330ff00'])
    (work/'ts.json').write_text(json.dumps(cases))
    ts=(src/'build/ts.rs').read_text()
    select=ts[ts.index('let (Some(bundle)'):ts.index('Ok(BuiltTs {')]
    observe=(oracle/'ts/observe.rs').read_text().replace('PAYLOAD',select)
    (work/'build/ts.rs').write_text(ts+'\n'+observe)
    (work/'build.rs').write_text((src/'build.rs').read_text().replace('mod ts;','pub mod ts;'))
    main=(src/'main.rs').read_text()
    helpers=main[main.index('fn surface_warnings('):main.rindex('}',0,main.index('fn tests('))+1]
    (work/'ts_cases.rs').write_text((oracle/'ts/cases.rs').read_text()+'\n'+helpers)
    rustc('ts_cases','ts_cases','-L','native=.','-l','static=ts',deps=deps)
    rows=run(2,'ts_rows',['./ts_cases'])
    vectors('ts',rows)
    code='from "shared.lsrk" import CliBuiltTs\nfrom "ts.lsrk" import cli_command_ts_build, cli_command_ts_publish, cli_ts_sidecar_count\n'
    for i,line in enumerate(rows.splitlines()):
        parts,hexstr,result=json.loads(line)
        ok='Ok' in result
        data=bytes(result['Ok']) if ok else result['Err'].encode()
        expected=len(data) if ok else -2
        code+=f'''pub fn test_cli_ts_{i}() -> bool:
	var bytes: FixedArray[u8,64]=fixed_new()
	var err: FixedArray[u8,256]=fixed_new()
	var size: FixedArray[u32,1]=fixed_new()
	let n=cli_command_ts_build(parts: {parts}, hex: {literal(hexstr.encode())}, edit bytes: bytes.as_mut_slice().take_mut({len(hexstr.encode())//2}), edit err: err.as_mut_slice().take_mut({0 if ok else len(data)}), edit size: size.as_mut_slice())
	return n=={expected}'''
        if not ok: code+=f' and size[0]=={len(data)}'
        if data: code+=f' and {"bytes" if ok else "err"}.as_slice().eq_at(0,{literal(data)})'
        code+='\n'
    replay('ts',code+(oracle/'ts/tests.in').read_text())
    text=run(2,'ts_generated',['./ts_cases','generated'])
    total,_,ok,_=text.split()
    assert int(total)>=1000000 and 0<int(ok)<int(total)
    evidence['rungs']['2'][-1].update(cases=int(total),accepted=int(ok))

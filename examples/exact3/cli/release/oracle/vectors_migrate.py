import json
from replay import lit
from vectors_verify import word,field
from vectors_why import compact,ordered

def cases(oracle):
    with (oracle/'migration.jsonl').open() as f:
        for i,(inventory,prior,root,trace,doc,text,errors) in enumerate(map(json.loads,f)):
            if errors:
                diag,=errors
                answer=word(0)+field(diag['id'])+field(diag['message'])
            else:
                v=ordered(doc,'from_exact2 stability_inventory os_support_policy checklist')
                if v['stability_inventory'] is not None:
                    v['stability_inventory']=[ordered(row,'id family owner_llp status freeze_gate') for row in v['stability_inventory']]
                v['os_support_policy']=ordered(v['os_support_policy'],
                    'required_ga_platforms conditional_ga_platforms post_1_0_platforms prior_minor_overlap_months deprecation_min_minors deprecation_min_months')
                answer=word(1)+field(compact(v))+text.encode()
            phase=0
            index=0
            for state,reply,listed,cut,file,source,data,op in trace:
                if phase==0:want=1 if prior and not inventory else 0
                elif reply==1:
                    assert phase in [1,3,4] and errors
                    want=0
                elif phase<3:want=phase+1
                elif phase==4:want=5
                else:
                    index+=int(phase==5)
                    want=4 if index<listed else 0
                assert op==want and state[0]==(op or 6)
                assert state[5:7]==[16777216,128] and state[2]==index
                phase=op
            assert phase==0 and trace[-1][0][7]==len(answer)
            yield [i,inventory,prior,root,trace,list(answer)]

def replay(oracle):
    parts=[(oracle/'migration_vectors.lsrk').read_text()]
    for i,inventory,prior,root,trace,answer in cases(oracle):
        parts.append(f"""pub fn test_xcli_migration_{i}() -> bool:
	facets fuel
	var st: FixedArray[u32,8]=fixed_new()
	var lines: FixedArray[u8,2048]=fixed_new()
	var d: FixedArray[u8,4096]=fixed_new()""")
        for state,reply,listed,cut,file,source,data,op in trace:
            args=f'inventory: {str(inventory).lower()},prior: {str(prior).lower()},reply: {reply},listed: {listed},truncated: {str(cut).lower()},root: {lit(root)},file: {lit(file)},source: {lit(source)},data: {lit(bytes(data))}'
            args+=',edit st: st.as_mut_slice(),edit lines: lines.as_mut_slice(),edit d: d.as_mut_slice()'
            parts.append(f'\tif xcli_migrate({args})!={op}: return false')
            if op:parts.append(f'\tif st[0]!={op} or st[2]!={state[2]} or st[5]!=16777216 or st[6]!=128: return false')
        parts.append(f'\treturn st[0]==6 and st[7]=={len(answer)} and d.as_slice().eq_at(0,{lit(bytes(answer))})')
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'migration.json').write_text(json.dumps(list(cases(oracle))))

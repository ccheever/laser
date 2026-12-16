from stage import *
import json, re
suite=['cargo','test','--offline','--locked','-p','contract','--test','it','--','forma_rows_','forma_set_param::','--test-threads=2']
def prepare():
    stage()
    shutil.copy(here/'adapter/packet.rs',src/'fe_packet.rs')
    with (src/'main.rs').open('a') as f: f.write('\nmod fe_packet;\n')
    with (src/'forma_history.rs').open('a') as f: f.write('\n'+(here/'adapter/history_rows.rs').read_text()+(here/'history_vectors.rs').read_text()+(here/'request_vectors.rs').read_text()+(here/'adapter/state_projection.rs').read_text().replace('state_projection','history_projection')+(here/'adapter/commented.rs').read_text()+(here/'comment_vectors.rs').read_text())
    with (src/'forma_rows.rs').open('a') as f: f.write('\n'+(here/'row_vectors.rs').read_text())
    original=(src/'forma_contract.rs').read_text()
    pre=original[original.index('fn state_edit('):].split('\n}')[0]+'\n}\n'
    pre=pre.replace('fn state_edit(', 'fn preformat(').replace('contract_syntax::fmt::format(&joined(&all, newline)).map_err(|e| e.message)','Ok(joined(&all, newline))')
    # Exercise the edit body independently of which surface spellings parse.
    projected='fn projected(text:&str,op:&ContractOp,style:&TestStyle)->Result<String,String>{\n'+pre[pre.index('    let (mut all, newline)'):]
    projected=projected.replace('contract_syntax::Attr','TestAttr')
    with (src/'forma_contract.rs').open('a') as f:
        f.write('\n'+(here/'split_vectors.rs').read_text()+pre+projected+(here/'adapter/state_projection.rs').read_text()+(here/'state_vectors.rs').read_text()+(here/'adapter/declarations.rs').read_text()+(here/'selection_vectors.rs').read_text())
    import projection
    with (src/'forma_param_lines.rs').open('a') as f: f.write('\n'+projection.module()+(here/'param_vectors.rs').read_text())
    p=src/'forma_ops.rs'
    p.write_text(p.read_text().replace('fn parse_ops(', 'fn stock_ops(')+'\n'+(here/'capture.rs').read_text()+(here/'extra.rs').read_text())
def collect():
    prepare()
    dest=work/'capture'
    if dest.exists(): shutil.rmtree(dest)
    dest.mkdir()
    temp=work.parent.parent/'forma-fixtures'
    temp.mkdir(exist_ok=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FE_CAPTURE=str(dest),FE_PARAMS=str(work/'params.jsonl'),FE_SPLIT=str(work/'split.jsonl'),FE_STATE=str(work/'state.jsonl'),FE_COMMENTS=str(work/'comments.jsonl'),FE_SELECTION=str(work/'selection.jsonl'),FE_ROWS=str(work/'rows.jsonl'),FE_HISTORY=str(work/'history.jsonl'),FE_REQUESTS=str(work/'requests.jsonl'),CARGO_PROFILE_TEST_DEBUG='0')
    subprocess.run(['cargo','test','--offline','--locked','-p','contract','--bin','contract','boundary_inputs'],cwd=tree,env=env,check=True)
    with (work/'capture.log').open('w') as log:
        r=subprocess.run(suite,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT)
    log=(work/'capture.log').read_text()
    print(log[-1200:])
    import suites
    outcome=dict(suites.summary(log),exit=r.returncode,command=' '.join(suite))
    cases=re.findall(r'^test (forma_\w+::\w+) \.\.\. ok$',log,re.M)
    return cases,outcome
if __name__=='__main__':collect()

def inputs():
    rows=[line for f in (work/'capture').iterdir() for line in f.read_text().splitlines()]
    return len(rows), sorted(set(rows))
def op_tests(rows,lit):
    tests=''
    for i,row in enumerate(rows):
        data,design,answer=json.loads(row)
        a,b,c=map(lambda x:lit(bytes(x).hex()),(data,design.encode(),answer))
        tests+=f'''pub fn test_cli_fe_ops_{i}() -> bool:
	var dst: FixedArray[u8, {max(len(answer),len(data)*2+128)}]=fixed_new()
	if cli_parse_ops(s: {a}, design: {b}, edit dst: dst.as_mut_slice())!={len(answer)}: return false
	return dst.as_slice().eq_at(0, {c})
'''
    return tests

def param_tests(rows,lit):
    tests=''
    for i,row in enumerate(rows):
        args=json.loads(row)
        def val(s):
            return lit((s.encode() if isinstance(s,str) else bytes(s)).hex())
        tests+=f'''pub fn test_cli_fe_param_{i}() -> bool:
	var dst: FixedArray[u8, 1024]=fixed_new()
'''
        if len(args)==2:
            data,expected=args
            expr=f'cli_line_of(s: {val(data)}, edit dst: dst.as_mut_slice())'
        else:
            text,names,spans,c,name,kind,default,attrs,add,expected=args
            tests+=f'\tvar spans: FixedArray[u32, {len(spans)}]=fixed_new()\n'
            tests+=''.join(f'\tspans[{j}]={x}\n' for j,x in enumerate(spans) if x)
            expr=f'cli_param_change(text: {val(text)}, names: {val(names)}, spans: spans.as_slice(), component: {val(c)}, name: {val(name)}, kind: {val(kind)}, default_value: {val(default)}, attrs: {val(attrs)}, adding: {str(add).lower()}, edit dst: dst.as_mut_slice())'
        tests+=f'\tif {expr}!={len(expected)}: return false\n\treturn dst.as_slice().eq_at(0, {val(expected)})\n'
    return tests

def history_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        data,rows,before,expected=json.loads(line)
        tests+=f'''pub fn test_cli_fe_history_{i}() -> bool:
	var dst: FixedArray[u8, 512]=fixed_new()
	var code: FixedArray[u32, 1]=fixed_new()
	var rows: FixedArray[u32, {max(1,len(rows))}]=fixed_new()
'''
        tests+=''.join(f'\trows[{j}]={x}\n' for j,x in enumerate(rows) if x)
        tests+=f'''	if cli_history_compare(s: {lit(bytes(data).hex())}, rows: rows.as_slice().take({len(rows)}), before: {before}, old: b"", fresh: b"", edit code: code.as_mut_slice(), edit dst: dst.as_mut_slice())!={len(expected)}: return false
	return code[0]==0 and dst.as_slice().eq_at(0, {lit(bytes(expected).hex())})
'''
    return tests

def row_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        fields=json.loads(line)
        def val(s):return lit(s.encode().hex())
        def array(key,values):
            nonlocal tests
            tests+=f'\tvar {key}: FixedArray[u32, {max(1,len(values))}]=fixed_new()\n'
            tests+=''.join(f'\t{key}[{j}]={x}\n' for j,x in enumerate(values) if x)
            return f'{key}.as_slice().take({len(values)})'
        tests+=f'pub fn test_cli_fe_row_{i}() -> bool:\n'
        if len(fields)==5:
            text,hashes,places,code,order=fields
            arg=array('places',places)
            tests+='\tvar order: FixedArray[u32, 8]=fixed_new()\n'
            tests+=f'\tif cli_splice(text: {val(text)}, hashes: {val(hashes)}, places: {arg}, edit order: order.as_mut_slice())!={code}: return false\n'
            tests+='\treturn '+(' and '.join(f'order[{j}]=={x}' for j,x in enumerate(order)) or 'true')+'\n'
        else:
            prop,row,state,have,want,layout,plain,code=fields
            ha=array('have',have)
            wa=array('want',want)
            tests+=f'\treturn cli_row_check(property: {val(prop)}, row: {val(row)}, said: b"", state: {val(state or "")}, has_said: false, has_state: {str(state is not None).lower()}, have: {ha}, want: {wa}, layout: {str(layout).lower()}, plain: {str(plain).lower()})=={code}\n'
    return tests

def state_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        text,names,attrs,header,state,row,value,setting,code,expected=json.loads(line)
        def val(s):return lit((s.encode() if isinstance(s,str) else bytes(s)).hex())
        tests+=f'''pub fn test_cli_fe_state_{i}() -> bool:
	var dst: FixedArray[u8, 512]=fixed_new()
	var attrs: FixedArray[u32, {max(1,len(attrs))}]=fixed_new()
'''
        tests+=''.join(f'\tattrs[{j}]={x}\n' for j,x in enumerate(attrs) if x)
        tests+=f'''	if cli_state_edit(text: {val(text)}, names: {val(names)}, attrs: attrs.as_slice().take({len(attrs)}), header: {header}, state: {val(state)}, row: {val(row)}, value: {val(value)}, setting: {str(setting).lower()}, edit dst: dst.as_mut_slice())!={code}: return false
	return dst.as_slice().eq_at(0, {val(expected)})
'''
    return tests

def request_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        mode,s,key,expected=json.loads(line)
        name={'seen':'seen_files','pairs':'history_pairs','files':'files_json'}.get(mode,'edit_field')
        args=f's: {lit(bytes(s).hex())}, '
        if key:args+=f'key: {lit(key.encode().hex())}, '
        if name=='edit_field':args+='needed: '+str(mode=='required').lower()+', '
        tests+=f'''pub fn test_cli_fe_request_{i}() -> bool:
	var dst: FixedArray[u8, 128]=fixed_new()
	if cli_{name}({args}edit dst: dst.as_mut_slice())!={len(expected)}: return false
	return dst.as_slice().eq_at(0, {lit(bytes(expected).hex())})
'''
    return tests

def selection_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        fields=json.loads(line)
        s=lit(bytes(fields[0]).hex())
        expected=fields[-1]
        def val(v):return lit(v.encode().hex())
        if len(fields)==3:
            expr=f'cli_edit_files(s: {s}, path: {val(fields[1])}, edit dst: dst.as_mut_slice())'
        else:
            _,named,name,component,_=fields
            expr=f'cli_file_of(s: {s}, named: {val(named or "")}, name: {val(name)}, explicit: {str(named is not None).lower()}, component: {str(component).lower()}, edit dst: dst.as_mut_slice())'
        tests+=f'''pub fn test_cli_fe_selection_{i}() -> bool:
	var dst: FixedArray[u8, 256]=fixed_new()
	if {expr}!={len(expected)}: return false
	return dst.as_slice().eq_at(0, {lit(bytes(expected).hex())})
'''
    return tests

def comment_tests(lines,lit):
    tests=''
    for i,line in enumerate(lines):
        text,names,attrs,batch,expected=json.loads(line)
        tests+=f'''pub fn test_cli_fe_comments_{i}() -> bool:
	var attrs: FixedArray[u32, {max(1,len(attrs))}]=fixed_new()
'''
        tests+=''.join(f'\tattrs[{j}]={x}\n' for j,x in enumerate(attrs) if x)
        tests+=f'''	return cli_history_commented(text: {lit(text.encode().hex())}, names: {lit(bytes(names).hex())}, attrs: attrs.as_slice().take({len(attrs)}), style: b"S", state: b"hover", row: b"color", removed: {lit(bytes(batch).hex())})=={expected}
'''
    return tests

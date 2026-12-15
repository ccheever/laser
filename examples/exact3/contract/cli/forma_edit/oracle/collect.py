from stage import *
import json, re
suite=['cargo','test','--offline','--locked','-p','contract','--test','it','--','forma_rows_','forma_set_param::','--test-threads=2']
def prepare():
    stage()
    shutil.copy(here/'adapter/packet.rs',src/'fe_packet.rs')
    with (src/'main.rs').open('a') as f: f.write('\nmod fe_packet;\n')
    with (src/'forma_param_lines.rs').open('a') as f: f.write('\n'+(here/'param_vectors.rs').read_text())
    p=src/'forma_ops.rs'
    p.write_text(p.read_text().replace('fn parse_ops(', 'fn stock_ops(')+'\n'+(here/'capture.rs').read_text()+(here/'extra.rs').read_text())
def collect():
    prepare()
    dest=work/'capture'
    if dest.exists(): shutil.rmtree(dest)
    dest.mkdir()
    temp=work.parent.parent/'forma-fixtures'
    temp.mkdir(exist_ok=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FE_CAPTURE=str(dest),FE_PARAMS=str(work/'params.jsonl'),CARGO_PROFILE_TEST_DEBUG='0')
    subprocess.run(['cargo','test','--offline','--locked','-p','contract','--bin','contract','fe_boundary_inputs'],cwd=tree,env=env,check=True)
    with (work/'capture.log').open('w') as log:
        r=subprocess.run(suite,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT)
    log=(work/'capture.log').read_text()
    print(log[-1200:])
    r.check_returncode()
    cases=re.findall(r'^test (forma_\w+::\w+) \.\.\. ok$',log,re.M)
    assert cases
    return cases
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

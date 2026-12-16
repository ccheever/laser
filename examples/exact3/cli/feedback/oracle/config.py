import json,shutil
from replay import lit

def inputs():
    for s in ('', 'null','{}','{"projects":null}','{"projects":{},"allow_source_disclosure":true}',
              '{"allow_source_disclosure":true,"projects":[]}',
              '{"allow_source_disclosure":true,"allow_source_disclosure":false}',
              '[{},true]', '[{},true,0]',r'{"\u0070rojects":{"z":{"mode":"local"}}}',
              '{"allow_source_disclosure":true,"unknown":[null,{"projects":[]}]}',
              '{"allow_source_disclosure":true,"very long so it does not fit the field buffer":null}',
              '{"projects":{"a":{"mode":"ask"},"a":{"mode":"local"}}}',
              '{"projects":{"z":["ask"],"β":["local",true,""],"a":["never",false,null]}}',
              '{"projects":{"a":{"mode":"never"}},"projects":{}}',
              r'{"projects":{"\u0001":{"mode":"local","cohort_project_id":"\uD83D\uDC99\/\\\""}}}',
              '{"allow_source_disclosure":true}x', '{"allow_source_disclosure":1}',
              '{"projects":{"a":{"mode":"ask"},"b":{"mode":"bad"}}}'):
        yield s
    yield '{"allow_source_disclosure":true,"projects":{"*":{"Mode":"never"}}}'
    yield '{"ALLOW_SOURCE_DISCLOSURE":true}'
    yield '{"projects":{"A":{"mode":"local"},"a":{"mode":"never"}}}'
    for v in ('1e900',r'"\ud800"','['*140+'true'+']'*140,r'{"\ud800":1}', '0.','0.e+3','01','[1,]','{"a":0,}',r'"\z"',r'"\uZZZZ"',r'[null,false,true,-1.27E+67,{},[],{"a": [1, "x\t"]}]'):
        yield '{"allow_source_disclosure":true,"extra":'+v+'}'
    yield '{"extra":1'
    yield '{"allow_source_disclosure":true,"extra":{"a"x1}}'
    yield '{"projects":{"a":{"mode":"'+'x'*33+'"}}}'
    for entry in ('null','true','[]','["ask",false,null,0]','{}','{"mode":"ask","unknown":{"a":[1]}}',
                  '{"mode":{"ask":null}}','{"mode":{"local":1}}','{"mode":"NEVER"}','{"mode":"ask","mode":"ask"}',
                  '{"include_surface":true,"mode":"local","cohort_project_id":null}',
                  '{"mode":"ask","include_surface":1}','{"mode":"always","cohort_project_id":false}'):
        yield '{"allow_source_disclosure":true,"projects":{"*":'+entry+'}}'

def compare(run,w,oracle,capture=False):
    import identity
    original=run.tree/'cli/src/ops/feedback/identity.rs'
    shutil.copy(original,w)
    identity.stage(oracle,original,w/'ad_identity.rs')
    (w/'config_inputs.jsonl').write_text(''.join(json.dumps(s)+'\n' for s in inputs()))
    shutil.copy(oracle/'config_cases.rs',w)
    run.link(w/'config_cases.rs','config_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'config_cases')
    if capture and not (oracle/'config.jsonl').exists():(oracle/'config.jsonl').write_text(out)
    assert out==(oracle/'config.jsonl').read_text()
    return len(out.rstrip('\n').split('\n'))

def replay(oracle):
    tests='''
fn xf_config_test(op: u32,s,key,label: Slice[u8],flag: bool,want: Slice[u8],a,b: u32) -> bool:
    var tmp: FixedArray[u8,512]=fixed_new()
    var d: FixedArray[u8,1024]=fixed_new()
    var rows: FixedArray[u32,512]=fixed_new()
    var info: FixedArray[u32,2]=fixed_new()
    let n=xcli_config(op:,s:,key:,label:,flag:,edit tmp: tmp.as_mut_slice(),edit rows: rows.as_mut_slice(),edit d: d.as_mut_slice(),edit info: info.as_mut_slice())
    return n==as_i64(want.len) and d.as_slice().eq_at(0,want) and info[0]==a and info[1]==b
'''.replace('    ','\t')
    for i,(s,op,key,label,flag,want,(a,b)) in enumerate(map(json.loads,(oracle/'config.jsonl').read_text().strip().split('\n'))):
        args=f'op: {op},s: {lit(s)},key: {lit(key)},label: {lit(label)},flag: {str(flag).lower()},want: {lit(want)},a: {a},b: {b}'
        tests+=f'pub fn test_xcli_config_{i}() -> bool:\n\treturn xf_config_test({args})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('map order','if c<0:', 'if c>0:','config_0'),
        ('duplicate','if (seen[depth]&field)!=0:', 'if (seen[depth]&field)==0:','config_0'),
        ('missing mode','(seen[3]&1)==0','(seen[3]&1)==1','config_0'),
        ('project lookup','let direct=xf_cfg_find(rows:,tmp:,key:)','let direct=xf_cfg_find(rows:,tmp:,key: b"z")','config_4'),
        ('disclosure','if flag: rows[1]=1','if not flag: rows[1]=1','config_8'),
        ('include','if op==6 and flag','if op==5 and flag','config_26'),
        ('cohort','rows[p+4]=label.len','rows[p+4]=0','config_12'),
        ('wildcard','wild=rows[other+2]&3','wild=0','config_5'),
    ]
    return batch.refuse(run,body,tests,['config'],seeds,3,'feedback')

def stage(s):
    s=s.replace('cfg.allow_source_disclosure,','identity::config(0,&cfg,"","",false).1[0]!=0,')
    a=s.index('    let mut cfg = load_config();',s.index('fn act_set_mode('))
    b=s.index('    if let Err(e) = save_config(&cfg)',a)
    s=s[:a]+'''    let raw=load_config();
    let key=canonical_project_key(cwd);
    let cfg=identity::config(4+feedback_gate(&mode),&raw,&key,"",include_surface).0;
'''+s[b:]
    a=s.index('    let mut cfg = load_config();',s.index('fn act_source_disclosure('))
    b=s.index('    if let Err(e) = save_config(&cfg)',a)
    s=s[:a]+'''    let cfg=identity::config(2,&load_config(),"","",allow).0;
'''+s[b:]
    a=s.index('    let mut cfg = load_config();',s.index('fn act_cohort('))
    b=s.index('    if let Err(e) = save_config(&cfg)',a)
    s=s[:a]+'''    let raw=load_config();
    let key=canonical_project_key(cwd);
    let cfg=identity::config(3,&raw,&key,label,false).0;
'''+s[b:]
    assert 'cfg.projects' not in s and 'cfg.allow_source_disclosure' not in s
    return s

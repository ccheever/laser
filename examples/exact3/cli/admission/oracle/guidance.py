import json,re,shutil,os
from replay import lit

def compare(run,oracle,w,capture=False):
    src=(run.tree/'apple/tool/src/admit.rs').read_text().split('pub fn format_refusal_guidance(')[1].split('\n}')[0]
    keys=re.findall(r'\(\s*"([^"]+)",',src)
    assert len(keys)==len(set(keys))==10
    (w/'guide_keys').write_text('\n'.join(keys))
    shutil.copy(oracle/'adapter/guidance.rs',w)
    shutil.copy(oracle/'guidance_cases.rs',w)
    run.link(w/'guidance_cases.rs','guidance_cases','-L','.','-lstatic=manual')
    result=run.run(w/'guidance_cases')
    if capture:(oracle/'guidance.jsonl').write_text(result)
    assert (oracle/'guidance.jsonl').read_bytes()==result.encode()
    run.report['guidance_cases']=len(result.splitlines())
    assert run.report['guidance_cases']==288
    print('Guidance',run.report['guidance_cases'],flush=True)

def controls(run,oracle,w):
    s=(oracle/'adapter/guidance.rs').read_text()
    i=s.index('    let mut bytes')
    output={}
    for name,text in [('skip',s[:i]+'    None\n}\n'),('replace',s.replace('return Some(String::from_utf8(bytes).unwrap());','return Some("changed".into());'))]:
        (w/'guidance.rs').write_text(text)
        run.link(w/'guidance_cases.rs','guide_control','-L','.','-lstatic=manual')
        os.environ['XCLI_GUIDANCE_CONTROL']='1'
        try:answers=run.run(w/'guide_control').splitlines()
        finally:del os.environ['XCLI_GUIDANCE_CONTROL']
        expected=sum(bool(v[-1]) for v in source(oracle))
        assert len(answers)==288 and answers.count('1')==expected>0
        output[name]=expected
    (w/'guidance.rs').write_text(s)
    run.report['guidance_controls']=output
    print('Guidance controls',output,flush=True)

def source(oracle):
    return [json.loads(line) for line in (oracle/'guidance.jsonl').read_bytes().splitlines()]

def replay(oracle):
    cases=[]
    for i,(key,preview,answer) in enumerate(source(oracle)):
        answer=(answer or '').encode()
        cases.append(f"""pub fn test_cli_guidance_{i}() -> bool:
	facets fuel
	var data: FixedArray[u8,256]=fixed_new()
	let size=xcli_platform_guidance(preview: {str(preview).lower()},key: {lit(key)},edit dst: data.as_mut_slice())
	return size=={len(answer)} and data.as_slice().eq_at(0,{lit(answer)})""")
    return '\n'+'\n'.join(cases)+'\n'

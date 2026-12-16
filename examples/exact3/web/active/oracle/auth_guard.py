"""Compile each stock substitution into its own branch of the test crate."""
from pathlib import Path
import json,re

def branches(root,src):
    path=src/'auth.rs'
    text=path.read_text()
    # Keep include_str! relative to the original directory. Don't duplicate
    # the test module. Promote private functions only in the reference copy.
    stock=(root/'web/src/auth.rs').read_text().split('#[cfg(test)]')[0]
    (src/'auth_reference.rs').write_text(stock.replace('fn account_script(', 'pub(super) fn account_script('))
    names=[]
    def insert(m):
        name=m[1]
        names.append(name)
        args=', '.join(re.findall(r'\b(\w+)\s*:\s+(?!:)',m[2]))
        return m[0]+'\n    if k::substituted("'+name+'") { return auth_reference::'+name+'('+args+'); }'
    text=re.sub(r'^(?:pub\(crate\) )?fn (?!fetches\()([a-z_]+)\(([^)]*)\)[^{]*\{',insert,text,flags=re.M)
    assert set(names)=={'lower','declared','refusal','factory','seen','reply_fields','account_script','runtime'}
    path.write_text(text+'\n#[path="auth_reference.rs"] mod auth_reference;\n')
    cases=Path('oracle/auth_cases.rs').read_text()
    cases=cases.replace('    let rows = auth_cases();','''    k::trace("");
    let rows = auth_cases();
    let trace = k::finish();
    let mut refused = Vec::new();
    for name in '''+json.dumps(names)+''' {
        k::trace(name);
        let swapped = auth_cases();
        let other = k::finish();
        assert_eq!(swapped, rows, "substitution {name}");
        let key = if name=="account_script" {"web_active_account_script".to_owned()}
            else {format!("web_active_auth_{name}")};
        let called=|s:&str| s.lines().any(|r| r.split_whitespace().next()==Some(key.as_str()));
        assert!(called(&trace) && !called(&other), "unguarded {name}: {trace} vs {other}");
        k::trace(match name {
            "lower"=>"web_active_auth_lower",
            "runtime"=>"web_active_auth_runtime",
            "declared"=>"web_active_auth_declared",
            "refusal"=>"web_active_auth_refusal",
            "seen"=>"web_active_auth_seen",
            "factory"=>"web_active_auth_factory",
            "account_script"=>"web_active_account_script",
            "reply_fields"=>"web_active_auth_reply_fields",
            _=>unreachable!(),
        });
        let poisoned=auth_cases();
        let changed=k::finish();
        assert!(called(&changed) && poisoned!=rows,"ignored K answer {name}");
        refused.push(name);
    }
    std::fs::write(std::env::var_os("AUTH_TRACE").unwrap(), trace).unwrap();
    std::fs::write(std::env::var_os("AUTH_SWAPS").unwrap(), refused.join("\\n")).unwrap();''')
    assert 'AUTH_TRACE' in cases
    return cases,names

def arrays(**items):
    out=''
    for name,values in items.items():
        out+=f'\tvar {name}: FixedArray[u32,{max(len(values),1)}]=fixed_new()\n'
        for i,value in enumerate(values):
            out+=f'\t{name}[{i}]={value}\n'
    return out

def replay(lit):
    out=''
    def b(s): return lit(s.encode().hex())
    def pool(strings):
        data=bytearray()
        ends=[]
        for s in strings:
            data+=s.encode()
            ends.append(len(data))
        return data,ends
    for i,line in enumerate(Path('oracle/auth-cases.jsonl').read_text().splitlines()):
        v=json.loads(line)
        if v['op']=='other':continue
        out+=f"\npub fn test_web_active_{v['op']}_rust_{i}() -> bool:\n\tfacets fuel\n"
        if v['op']=='lower':
            original,ends=pool(v['original'])
            data,expected=pool(v['strings'])
            out+=arrays(sources=v['sources'],fetches=v['fetches'],ends=ends+[0]*16)
            out+=f'''	var data: FixedArray[u8,{len(data)+128}]=fixed_new()
	var rows: FixedArray[u32,28]=fixed_new()
	let old={lit(original.hex())}
	for i in 0..<old.len: data[i]=old[i]
	let n=web_active_auth_lower(sources: sources.as_slice(), fetches: fetches.as_slice(), parts: {v["parts"]}, original: {len(ends)}, session: {b(v["session"])}, login: {b(v["login"])}, logout: {b(v["logout"])}, edit bytes: data.as_mut_slice(), edit ends: ends.as_mut_slice(), edit outrows: rows.as_mut_slice())
	if n!={len(v["rows"])} or not data.as_slice().eq_at(0,{lit(data.hex())}): return false
'''
            for name,values in [('ends',expected),('rows',[len(expected)]+sum(v['rows'],[]))]:
                for j,n in enumerate(values):out+=f'\tif {name}[{j}]!={n}: return false\n'
        else:
            out+=arrays(rows=v['rows'],fetches=v['fetches'],gates=[v['gate']]*len(v['rows']))
            out+=f'''	var script: FixedArray[u8,16384]=fixed_new()
	var tmp: FixedArray[u8,16384]=fixed_new()
	var dst: FixedArray[u8,16384]=fixed_new()
	var progress: FixedArray[u32,1]=fixed_new()
	let n=web_active_auth_runtime(web: {int(v["web"])}, pages: {int(v["pages"])}, gates: gates.as_slice(), rows: rows.as_slice(), fetches: fetches.as_slice(), app: {b(v["app"])}, issuer: {b(v["issuer"])}, session: {b(v["session"])}, activation: {b(v["input"])}, edit script: script.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice(), edit progress: progress.as_mut_slice())
'''
            value=v['activation']
            if v['error'] is None:out+=f'\tif n!={len(value.encode())}: return false\n'
            else:
                out+=f'''	if n>=0: return false
	if web_active_auth_error(code: n, edit dst: tmp.as_mut_slice())!={len(v["error"].encode())}: return false
	if not tmp.as_slice().eq_at(0,{b(v["error"])}): return false
'''
                if v['web']:out+=f'\tif progress[0]!={len(value.encode())}: return false\n'
            if v['web']:out+=f'\tif not dst.as_slice().eq_at(0,{b(value)}): return false\n'
        out+='\treturn true\n'
    return out

import shutil,json
from replay import lit

def stage(oracle,s):
    a=s.index('fn collector_endpoint(')
    b=s.index('fn create_private_temp_body(',a)
    c=s.index('fn escape_curl_config_value(',b)
    d=s.index('fn curl_request(',c)
    e=s.index('    if !out.status.success()',d)
    f=s.index('fn prompt_dev_tty(',e)
    g=s.index('        Ok(matches!(',f)
    h=s.index('    }',g)
    s=s[:a]+(oracle/'adapter/collector.rs').read_text()+'\n'+s[b:c]+s[d:e]+'''    let ok=out.status.success();
    http_result(ok,if ok{&out.stdout}else{&out.stderr})
}
'''+s[f:g]+'''        Ok(confirmed(&line))
'''+s[h:]
    return s.replace('format!("{}/v2/diary", endpoint.trim_end_matches(\'/\'))','diary_url(&endpoint,None)').replace('format!("{}/v2/diary/{id}", ep.trim_end_matches(\'/\'))','diary_url(&ep,Some(id))').replace('prompt_dev_tty("Send this exact3 feedback payload to collector? [y/N] ")','prompt_dev_tty(&collector_word(7))')

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/mod.rs').read_text()
    blocks=[('const DEFAULT_ENDPOINT:', '#[derive'),('fn collector_endpoint(','fn create_private_temp_body('),('fn escape_curl_config_value(','fn curl_request(')]
    body='\n'.join(s[s.index(a):s.index(b,s.index(a))] for a,b in blocks)
    body+='\nfn http_result(ok:bool,bytes:&[u8])->Result<(u16,String),String>{\n'+s[s.index('    if !out.status.success()'):s.index('fn prompt_dev_tty(')].replace('out.status.success()','ok').replace('&out.stdout','bytes').replace('&out.stderr','bytes')
    a=s.index('        Ok(matches!(',s.index('fn prompt_dev_tty('))
    body+='fn confirmed(line:&str)->bool{'+s[a:s.index('    }',a)].strip()[3:-1]+'}\n'
    body+='fn diary_url(ep:&str,sid:Option<&str>)->String{let endpoint=ep; if let Some(id)=sid{'+s.split('let url = ')[2].split(';')[0]+'}else{'+s.split('let url = ')[1].split(';')[0]+'}}\n'
    (w/'orig_collect.rs').write_text(body)
    shutil.copy(oracle/'adapter/collector.rs',w/'ad_collect.rs')
    shutil.copy(oracle/'collector_cases.rs',w)
    run.link(w/'collector_cases.rs','collector_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'collector_cases')
    if capture and not (oracle/'collector.jsonl').exists():(oracle/'collector.jsonl').write_text(out)
    assert out==(oracle/'collector.jsonl').read_text()
    return dict(rows=out.count('\n'),generated=20000)

def replay(oracle):
    tests=r'''
fn xf_collect_case(s,error,header,url,delete_url: Slice[u8],reject,confirmed: bool) -> bool:
    var d: FixedArray[u8,160]=fixed_new()
    let code=xcli_endpoint(s:)
    if code==0:
        if error.len!=0: return false
    else:
        if xcli_collector_word(id: code,edit d: d.as_mut_slice())!=as_i64(error.len) or not d.as_slice().eq_at(0,error): return false
    let n=xcli_header(s:,edit d: d.as_mut_slice())
    if reject:
        if n!= -2 or xcli_collector_word(id: 6,edit d: d.as_mut_slice())!=as_i64(header.len): return false
    else if n!=as_i64(header.len): return false
    if not d.as_slice().eq_at(0,header) or xcli_confirm(s:)!=confirmed: return false
    if xcli_diary_url(endpoint: s,id: b"",remove: false,edit d: d.as_mut_slice())!=as_i64(url.len) or not d.as_slice().eq_at(0,url): return false
    return xcli_diary_url(endpoint: s,id: b"entry",remove: true,edit d: d.as_mut_slice())==as_i64(delete_url.len) and d.as_slice().eq_at(0,delete_url)
fn xf_collect_env(explicit: bool,s,env,want: Slice[u8],available: bool) -> bool:
    if (xcli_identity_env(op: 0,s: env)==1)!=available: return false
    let source=xcli_endpoint_source(explicit:,value: s,env:)
    if source==0: return explicit and xf_exact(s:,w: want)
    if source==1: return not explicit and xf_exact(s: env,w: want)
    var d: FixedArray[u8,48]=fixed_new()
    return source==2 and xcli_collector_word(id: 0,edit d: d.as_mut_slice())==as_i64(want.len) and d.as_slice().eq_at(0,want)
fn xf_collect_result(ok: bool,s,want: Slice[u8],code: i64) -> bool:
    var d: FixedArray[u8,64]=fixed_new()
    var result: FixedArray[u32,2]=fixed_new()
    let n=xcli_http_result(ok:,bytes: s,edit d: d.as_mut_slice(),edit result: result.as_mut_slice())
    return n==code and result[1]==want.len and d.as_slice().eq_at(result[0],want)
'''.replace('    ','\t')
    for i,v in enumerate(map(json.loads,(oracle/'collector.jsonl').read_text().rstrip('\n').split('\n'))):
        if v[0]==0:
            _,s,(e,h,c,url,delete)=v
            value=h.get("Err") or h["Ok"]
            call=f'xf_collect_case(s: {lit(s)},error: {lit(e.get("Err",""))},header: {lit(value)},url: {lit(url)},delete_url: {lit(delete)},reject: {str("Err" in h).lower()},confirmed: {str(c).lower()})'
        elif v[0]==1:
            _,s,env,(endpoint,token)=v
            call=f'xf_collect_env(explicit: {str(s!=None).lower()},s: {lit(s or "")},env: {lit(env or "")},want: {lit(endpoint)},available: {str(token!=None).lower()})'
        else:
            _,ok,s,r=v
            code,body=r["Ok"] if ok else (-3,r["Err"])
            call=f'xf_collect_result(ok: {str(ok).lower()},s: {lit(bytes(s))},want: {lit(body)},code: {code})'
        tests+=f'pub fn test_xcli_collect_{i}() -> bool:\n\treturn {call}\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('octet','b"127."','b"126."','collect_21'),
        ('port','s.tail(a+1),limit: 65535','s.tail(a+1),limit: 65534','collect_22'),
        ('leading zero','i-a>1','i-a>2','collect_27'),
        ('embedded','b"0.0.0.1"','b"0.0.0.2"','collect_40'),
        ('scope','limit: 4294967295','limit: 4294967296','collect_47'),
        ('control','x<32','x<9','collect_61'),
        ('userinfo','s[i]==64','s[i]==63','collect_4'),
        ('source','if explicit:', 'if not explicit:', 'collect_79'),
        ('prompt','w: b"yes"','w: b"ye"','collect_57'),
        ('separator','endpoint[n-1]==47','endpoint[n-1]==45','collect_6'),
        ('header','x==34 or x==92','x==34 and x==92','collect_60'),
        ('body','result[1]=at-1','result[1]=at','collect_98'),
        ('status','if code>65535','if code>=65535','collect_90')]
    return batch.refuse(run,body,tests,['collector'],seeds,3,'feedback')

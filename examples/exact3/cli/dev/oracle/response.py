import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev/server.rs').read_text()
    (w/'orig_response.rs').write_text(src[src.index('fn inject_reload('):])
    shutil.copy(oracle/'adapter/response.rs',w/'ad_response.rs')
    shutil.copy(oracle/'response_cases.rs',w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'response_cases.rs','response_cases','-L','.','-lstatic=manual')
    actual=run.run(w/'response_cases')
    assert actual==(oracle/'response.jsonl').read_text()
    return dict(writes=864,html=26)


def replay(oracle):
    import json,collections
    from replay import lit
    tests=r'''
fn xds_html_test(error: bool,src,revision,want: Slice[u8]) -> bool:
    var d: FixedArray[u8,512]=fixed_new()
    var n: i64=0
    if error: n=xcli_error_page(message: src,edit d: d.as_mut_slice())
    else: n=xcli_reload(body: src,revision:,edit d: d.as_mut_slice())
    return n==as_i64(want.len) and d.as_slice().eq_at(0,want)

fn xds_header_test(code: u32,ext: Slice[u8],size: u64,has: bool,loc,want: Slice[u8]) -> bool:
    var d: FixedArray[u8,256]=fixed_new()
    let kind=xcli_mime(ext:)
    let n=xcli_http_header(code:,kind:,size:,has:,loc:,edit d: d.as_mut_slice())
    return n==as_i64(want.len) and d.as_slice().eq_at(0,want)
'''.replace('    ','\t')
    seen=collections.Counter()
    for name,*case in map(json.loads,(oracle/'response.jsonl').read_text().splitlines()):
        if name=='header':
            code,ext,size,loc,want=case
            expr=f'xds_header_test(code: {code},ext: {lit(ext)},size: {size},has: {str(loc is not None).lower()},loc: {lit(loc or "")},want: {lit(want)})'
        else:
            expr=f'xds_html_test(error: {str(name=="error").lower()},src: {lit(case[0])},revision: {lit(case[1] if name=="reload" else "")},want: {lit(case[-1])})'
        tests+=f'pub fn test_xcli_http_{name}_{seen[name]}() -> bool:\n\treturn {expr}\n'
        seen[name]+=1
    for head,steps in [('true',[0,1,3,0]),('false',[0,1,2,3,0])]:
        expr=' and '.join(f'xcli_http_send(step: {a},head: {head})=={b}' for a,b in zip(steps,steps[1:]))
        tests+=f'pub fn test_xcli_http_head_{head}() -> bool:\n\treturn {expr}\n'
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('last body','let j=body.len-7-i','let j=i','reload_6'),
        ('bad byte',r'\xef\xbf\xbd',r'\xef\xbf\xbe','reload_12'),
        ('interval','catch{}},400','catch{}},401','reload_1'),
        ('escape','b"&amp;"','b"&AMP;"','error_1'),
        ('template','Exact dev: build failed','Exact: build failed','error_0'),
        ('mime','b"image/png"','b"image/jpg"','header_36'),
        ('reason','code==301','code==311','header_6'),
        ('length','x: size','x: size+1','header_8'),
        ('location','or loc[i]==127','or loc[i]==126','header_4'),
        ('head','step==1 and not head','step==1 and head','head_true'),
        ('flush','step==1 or step==2','step==1 or step==4','head_false')]
    return batch.refuse(run,body,tests,['response'],[(a,b,c,'http_'+d) for a,b,c,d in seeds],4,'dev')

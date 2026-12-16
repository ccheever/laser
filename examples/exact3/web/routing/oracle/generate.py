"""Link pinned private Rust spans, the actual routing adapters and the fresh K archive."""
from pathlib import Path
import json, os, re, shutil

def compare(w,src,run,stage,bench=False):
    body=(src/'routes.rs').read_text()
    # Replace the two sibling callbacks by observations of their request and argument.
    href=body[body.index('pub(crate) fn href('):body.index('pub(crate) fn href_helper(')]
    href=href.replace('plan: &Plan','router: bool').replace('plan.router.is_some()', 'router')
    href=href.replace('address(plan, &normalized)?','format!("A{normalized}")').replace('exact_location::url::canonical(base)','format!("C{base}")')
    literal=body[body.index("            || !url.starts_with('/')"):body.index('        {\n            return Err(refusal(',body.index("            || !url.starts_with('/')"))]
    names=body[body.index('        for name in plan'):body.index('\n    }\n    names',body.index('        for name in plan'))]
    names=names.replace('plan\n            .str(r.pattern)','pattern').replace('first(name)','!names.contains(&name)')
    (w/'grammar.rs').write_text(href+'\nfn invalid(url:&str)->bool {false '+literal+'}\nfn params(pattern:&str)->Vec<&str>{let mut names=vec![];'+names+' names}\n')
    tail=body[body.index('    let source = select_template(&source, "split-push"'):body.index('pub(crate) fn development(')]
    tail=tail.replace('!plan.route_splits.is_empty()','push').replace('plan.facts.development','dev').replace('!slots.is_empty()','slots').replace('split::selected(plan)','split')
    tail=re.sub(r'plan.facts\s*.embed_non_doc\s*.get\(\)','embed',tail)
    part=body[body.index('fn checked_route_hooks('):body.index('// A declared visit frame')]
    with (w/'grammar.rs').open('a') as stream:
        stream.write('use active::events::replace_once;\n'+part+"""
fn finish(source:String,flags:u32,root:u32,blur:&str)->Result<String,String>{
    let [push,redo,saved_router,slots,authored_shorten,dev,expanded,split,overlay,embed]=
        [1,2,4,8,16,32,64,128,256,512].map(|bit|flags&bit!=0);
    let frames:Vec<usize>=vec![];
    let pane=format!("r.querySelector('[data-k=n{root}]')");
"""+tail)
    a=Path('oracle/adapter/requests.rs').read_text()
    part=a[:a.index('pub(crate) fn startup_activation')]+a[a.index('pub(crate) fn wire_transport'):]
    part=part.replace('fn launch_template','pub fn launch_template').replace('fn transport_with_headers','pub fn transport_with_headers')
    part+=Path('oracle/adapter/terms.rs').read_text().replace('\nfn decide(', '\npub fn decide(').replace('\nfn js_for_kind(', '\npub fn js_for_kind(')
    part+=Path('oracle/adapter/rows.rs').read_text().split('pub(crate) fn url_row')[0].replace('\nfn ', '\npub fn ')
    url=body[body.index('    let parts: Vec<_> = if r.notfound'):body.index('pub(crate) fn emit_url_rows(')]
    url=url.replace('plan.str(r.name)','name').replace('r.notfound','missing').replace('r.parent.map(|p|p.0)','parent')
    with (w/'grammar.rs').open('a') as stream:
        stream.write('fn url_expected(name:&str,pattern:&str,parent:Option<u32>,missing:bool)->serde_json::Value{\n'+url)
    part+='\npub '+Path('oracle/adapter/resolve.rs').read_text().split('fn route_for')[0]
    original=(src/'route_requests.rs').read_text()
    with (w/'grammar.rs').open('a') as stream:
        stream.write(original[original.index('fn own_params('):original.index('/// A gate at a document')])
    (w/'driver.rs').write_text(part)
    program=Path('oracle/generated.rs').read_text()
    if bench:
        program=program.replace('fn main(){','fn differential(){')+Path('oracle/seam_bench.rs').read_text()+'\nfn main(){routing_pairs()}\n'
    (w/'generated.rs').write_text(program)
    shutil.copy('oracle/adapter/lib.rs',w/'adapter.rs')
    code=(w/'webrouting.rs').read_text()
    # An early successful empty answer in place of the call. Run one fault at a
    # time against exactly the same oracle comparisons as the positive trial.
    pattern=r'(?m)^pub fn (web_\w+)\(.*?\) -> Result<\w+, LaserError> \{'
    code=re.sub(pattern,lambda m:m[0]+'\n    if crate::skip("'+m[1]+'") {return Ok(Default::default())}',code)
    (w/'fault.rs').write_text(code)
    run('rustc','--edition=2021','-O',w/'generated.rs','@'+str(w/'args'),'-L',w,'-lstatic=webrouting','-o',w/'generated',
        env=dict(os.environ,BINDINGS=str(w/'fault.rs')))
    if bench:
        results={}
        for line in run(w/'generated').splitlines():
            label,*nums=line.split()
            results.setdefault(label,[]).append(list(map(int,nums)))
        assert set(results)=={'url','record','resolve','window_href','window_template','window_list','duplicate'} and all(len(rows)==15 for rows in results.values())
        return results
    stage['generated']=json.loads(run(w/'generated'))
    skipped=[]
    for entry,total in stage['generated'].items():
        assert total>=1_000_000
        log=run(w/'generated','web_'+entry,fail=True)
        assert 'mismatch' in log, (entry,log)
        skipped.append(entry)
    stage['early_returns_detected']=skipped
    print(stage['generated'],flush=True)

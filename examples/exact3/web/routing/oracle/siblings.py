"""Exercise the landed codec, history and expression writers in the real routing fixture."""
from collections import Counter
from pathlib import Path
import os, platform, re, subprocess, shutil, json
from integration import prepare
from publication import inventory
from stock import totals, names, run_stock, paired


def join(k):
    # Providers precede routing in GROUPS.tsv. Keep their private helpers
    # together with their consumers. base_validate is already imported.
    expr=Path('../expressions')
    history=Path('../history')
    source=k.read_text()
    spec=Path('../routespec')
    codec='\n'.join((spec/f).read_text() for f in (spec/'order').read_text().splitlines() if f)
    for f in (Path('../sanitize/vendor/contract')).glob('*.lsrk'):
        shutil.copy(f,k.parent)
    shutil.copy('../sanitize/sanitize.lsrk',k.parent)
    for f in Path('../sanitize/vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(max(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())/f.name).read_bytes()
        shutil.copy(f,k.parent)
    groups={}
    def without_imports(text):
        lines=[]
        for line in text.splitlines():
            if line.startswith('from '):
                module,names=line.split(' import ')
                group=groups.setdefault(module,[])
                for name in names.split(', '):
                    if name not in group:group.append(name)
            else:lines.append(line)
        return '\n'.join(lines)
    body=without_imports(source)
    codec=without_imports(codec)
    imports='\n'.join(m+' import '+', '.join(g) for m,g in groups.items())
    text=(expr/'number_rows.lsrk').read_text()
    helpers=text[text.index('fn web_expressions_put('):text.index('fn web_expressions_hook(')]
    text=(history/'bytes.lsrk').read_text()
    numeric=text[text.index('fn web_history_add('):text.index('fn web_history_equal(')]
    numeric+=text[text.index('fn web_history_text('):text.index('fn web_history_order(')]
    keep=(history/'web_keep.lsrk').read_text()
    numeric+=keep[keep.index('fn web_history_replace('):].split('\n\n',1)[0]
    retention=(history/'route_kept_session.lsrk').read_text().split('// Request flags',1)[0]
    mutation=Path('../mutation')
    helpers_m=(mutation/'gates.lsrk').read_text().split('@export_abi')[0]
    frame=(mutation/'mutation.lsrk').read_text()
    emit=frame[frame.index('@export_abi\npub fn web_mutation_emit'):frame.index('@export_abi\npub fn web_mutation_release')]
    assemble=frame[frame.index('fn web_mutation_coordinates'):]
    pieces=[imports,helpers,(expr/'expr_script.lsrk').read_text(),codec,numeric,retention,
            (history/'route_scroll.lsrk').read_text(),body,helpers_m,emit,assemble,
            (mutation/'request.lsrk').read_text()]
    k.write_text(re.sub(r'(?m)^\t+',lambda m:'  '*len(m[0]),'\n\n'.join(pieces)))
    return k


def substitute(tree):
    src=tree/'web/src'
    # Use the routespec owner's packet projection and K readers as one unit.
    spec=Path('../routespec/oracle/adapter')
    def part(name):
        return (spec/(name+'.rs')).read_text()+'\n'
    common='#![allow(dead_code)]\n'+part('transport').replace('use routespec_ffi as k;', 'use crate::routing_abi as k;')+part('rows')+part('plan')
    codec=src/'route_codec.rs'
    original=codec.read_text()
    decl=original[original.index('/// Declared parameter'):original.index('impl CodecSpec')]
    writer=part('codec')
    writer=writer[:writer.index('    script(&d,',writer.index('fn emit_codec('))]+"""
    k::write("codec",16384+d.len(),|dst|{
        let mut buf=vec![0;dst.len().max(d.len())];
        let mut space=vec![0;buf.len()*16+128];
        k::web_route_codec_emit(&d,&mut space,&mut buf,dst)
    }).unwrap()
}
"""
    codec.write_text(common+'use crate::plan::Plan;\n'+decl+part('spec')+writer)
    (src/'route_locations.rs').write_text(common+part('location_input')+part('locations'))
    # The owner still supplies the carried-source operation and draft head.
    file=src/'mutation.rs'
    raw=file.read_text()
    lo=raw.index('    let body = if plan.str(f.body)',raw.index('fn request('))
    hi=raw.index('\n}',lo)
    raw=raw[:lo]+Path('oracle/adapter/mutation.rs').read_text()+raw[hi:]
    lo=raw.index('    if plan.facts.tx_split {',raw.index('    let head_length = head.len()'))
    hi=raw.index('    crate::admission::auth::runtime',lo)
    assembly=Path('../mutation/oracle/adapter/assemble.rs').read_text()
    assembly=assembly.replace('k::write(capacity,','k::write("mutation_frame",capacity,').replace(
        '&mut alternate,dst))?;', '&mut alternate,dst)).map_err(|n|format!("unexpected frame status {n}"))?;')
    file.write_text(raw[:lo]+assembly+raw[hi:]+'\nuse crate::routing_abi as k;\n')
    # Borrow the history owner's packet layout and selector projection.
    history=Path('../history/oracle/adapter')
    fields=(history/'input.rs').read_text()
    selector=fields[fields.index('    pub fn selector('):].split('\n}',1)[0]
    packet=fields[fields.index('#[derive(Default)]'):fields.index('    pub fn code(')]+selector+'\n}\n'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod history_input {\n'+packet+'}\n')
    scroll=src/'route_scroll.rs'
    body=scroll.read_text()
    start=body.index('    use crate::routes::select_template;',body.index('pub(crate) fn scroll_session('))
    end=body.index('\n}',start)
    bridge='''    let input=history_scroll_input(plan,kinds,retained,task,carry,private,(keep_rows,document_window));
    crate::routing_abi::write("history_scroll",22000,|dst|
        crate::routing_abi::web_route_scroll_emit(&input.m,&input.data,dst)).map_err(|_|"history scroll".into())'''
    projector=(history/'scroll.rs').read_text().split('\n}',1)[0]+'\n}\n'
    svg=body[body.index('    let svg = plan.nodes'):body.index('    let runtime = select_template(&runtime, "split-decl"')]
    projector=projector.replace('    let svg = history_svg(plan);',svg)
    scroll.write_text(body[:start]+bridge+body[end:]+'\n'+projector)
    # Restrict the expression substitution to the routing caller.
    routes=src/'routing_linked.rs'
    text=routes.read_text()
    session=(history/'kept.rs').read_text()
    session=session[session.index('fn history_session('):].split('\n}',1)[0]+'\n}\n'
    call='let kept=kept::session(plan,&before,dev)?;'
    assert text.count(call)==1
    text=text.replace(call,"""let (key,own)=kept::scope_key(plan)?;
    let held=history_session(plan,&before,dev,&key,own);
    let kept=k::write("kept_session",before.len()+key.len()+1024,|dst|
        k::web_kept_session(&held.m,&held.data,dst)).map_err(|_|"kept session")?;""")+'\n'+session
    original='crate::expr::script(plan, js, false, prelude_encodes(plan), census)?'
    assert text.count(original)==1
    routes.write_text(text.replace(original,'''{
        let head=crate::head::helper(plan,census);
        let helpers=plan.facts.expr_helpers.get().definitions(plan.facts.development,false)?;
        let encoding=encoder(plan,prelude_encodes(plan));
        k::write("expr_script",js.len()+head.len()+helpers.len()+encoding.len(),|dst|
            k::web_expr_script(js.as_bytes(),head.as_bytes(),helpers.as_bytes(),encoding.as_bytes(),dst))
            .map_err(|_|"expression script")?
    }'''))


def exercise(w,rust,run,stage,clean):
    tree=prepare(w,rust,run)
    trace=w/'siblings.tsv'
    site=w/'siblings-site'
    if site.exists():shutil.rmtree(site)
    trace.write_text('')
    env=dict(os.environ,WEB_ROUTING_DIR=str(w),WEB_ROUTING_TRACE=str(trace),EXACT_ROUTE_REQUESTS_OUT=str(site),
             CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(w/'linked-target'),RUST_TEST_THREADS='2')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',
         '--test','route_requests','--test','routed_items','--','--include-ignored']
    if platform.system()=='Darwin':
        cmd=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+cmd
    stage['commands'].append(' '.join(cmd))
    files=[tree/'web/src'/f for f in ['lib.rs','route_scroll.rs','routing_linked.rs','route_codec.rs','route_locations.rs','mutation.rs']]
    saved={f:f.read_bytes() for f in files}
    try:
        substitute(tree)
        res=subprocess.run(cmd,cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    finally:
        for f,body in saved.items():f.write_bytes(body)
    (w/'siblings.log').write_text(res.stdout)
    if res.returncode:
        out=Path('oracle/failures/siblings.txt')
        out.parent.mkdir(exist_ok=True)
        out.write_text(clean(res.stdout))
    calls=Counter(l.split('\t')[-2] for l in trace.read_text().splitlines())
    expected=json.loads(Path('oracle/publication.json').read_text())
    files=inventory(site)
    stage.update(totals(res.stdout),exit=res.returncode,failing_names=names(res.stdout),calls=dict(calls),
                 published=len(files),differences=sorted(k for k in files.keys()|expected.keys() if files.get(k)!=expected.get(k)))
    print('with providers',stage.get('passed'),stage.get('failed'),stage['published'],len(stage['differences']),flush=True)
    from reach import fixtures
    stage['isolated_encoder']=fixtures(res.stdout,trace)
    for entry in ['web_route_codec_read','web_routespec_locations','web_mutation_request','web_mutation_assemble']:
        assert calls[entry],entry
    assert calls['web_kept_session'] and calls['kept_session']
    assert calls['web_route_codec_emit'] and calls['codec']
    assert calls['history_scroll'] and calls['expr_script'] and calls['session'] and files==expected
    # Cargo reuses its test path for stock and linked builds.
    binary=Path(re.search(r'Running tests/route_requests.rs \((.*)\)',res.stdout)[1])
    assert binary.is_relative_to(w/'linked-target') and binary.is_file()
    shutil.copy(binary,w/'provider-requests')
    stage['stock']=run_stock(w,rust,clean,providers=True)['siblings']
    stage['complete']=res.returncode==0
    stage['matches_stock']=paired(stage['stock'],stage)
    if not stage['matches_stock']:raise RuntimeError('provider outcomes differ from stock')

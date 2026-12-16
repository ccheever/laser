from pathlib import Path
import json, os, platform, re, shutil, subprocess
from stock import compare, run_stock, totals
from collections import Counter

def replace_function(body,name,replacement=''):
    m=re.search(r'(?m)^(?:pub\(crate\) )?fn '+name+r'\b',body)
    assert m,name
    end=body.index('\n}',m.start())+2
    return body[:m.start()]+replacement+body[end:]

def prepare(w,rust,run):
    tree=w/'linked'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    out=tree/'web/src'
    src=rust/'web/src'
    lib=(src/'lib.rs').read_text().replace('mod activation_cache;', 'extern crate routing_abi;\nmod activation_cache;')
    # Keep the original source available for include_str! source contract tests.
    lib=lib.replace('pub(crate) mod routes;', '#[path="routing_linked.rs"]\npub(crate) mod routes;')
    shutil.copy(src/'routes.rs',out/'routes.rs')
    (out/'lib.rs').write_text(lib)
    build=(rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_ROUTING_DIR"));
    println!("cargo:rerun-if-changed={}/librouting_abi.rlib", env!("WEB_ROUTING_DIR"));''')
    (tree/'web/build.rs').write_text(build)
    for file,functions in [('routes',['select_template','checked_route_hooks','session_template','development','pane_attr','call','parameter_prelude','href','is_path_href','navigation_helpers']),
        ('route_requests',['attach_launch','startup_activation','wire_transport','launch_template','transport_with_headers','startup_carrier','decide','at','on_route','js','js_for_kind','own_params','initial_read','document','entry_matches'])]:
        body=(src/(file+'.rs')).read_text()
        body=body.replace('#[allow(clippy::too_many_arguments)]\n','')
        for name in functions:
            body=replace_function(body,name)
        body=body.replace('(self.startup || self.keyed) && !self.mutations','k::web_routing_decode(flags(self)).unwrap()==1')
        a='requests' if file=='route_requests' else 'routes'
        body+='\nuse crate::routing_abi as k;\n'+Path('oracle/adapter',a+'.rs').read_text()
        if file=='route_requests':
            shutil.copyfile('../shared/adapter/plan_view.rs',out/'routing_view.rs')
            body+='\n#[path="routing_view.rs"] mod routing_view;\n'
            body+=Path('oracle/adapter/resolve.rs').read_text()
            body+=Path('oracle/adapter/terms.rs').read_text()+Path('oracle/adapter/launch.rs').read_text()
        if file=='routes':
            body=body[:body.index('    let root = format!("r.querySelector')]+body[body.index('    let frames ='):body.index('    let pane = match frames')]+body[body.index('    let overlay = plan.nodes'):]
            body=re.sub(r'item.then\(\|\| format!.*','item.then_some(id as u32)',body)
            start=body.index('    if !plan.nodes.iter().any(|node| entry_frame')
            end=body.index('\n}',start)+2
            body=body[:start]+Path('oracle/adapter/session.rs').read_text()+body[end:]
            for name in 'record_key url_row multiple_roots entry_frame literal_documents documents admit commit_call input expanded joined_fact enabled stateful activated repeat_page_gates wrap_direct_handlers commit_blurs visit_state visit_runtime varies lowered_inputs'.split():
                body=replace_function(body,name)
            body+=Path('oracle/adapter/facts.rs').read_text()
            from bridge import script,tables
            body=tables(script(body))+Path('oracle/adapter/rows.rs').read_text()+Path('oracle/adapter/publication.rs').read_text()
            file='routing_linked'
        (out/(file+'.rs')).write_text(body)
    from boundary import instrument
    instrument(w)
    run('rustc','--edition=2021','--crate-name','routing_abi','--crate-type=rlib','-O',
        'oracle/adapter/lib.rs','-L',w,'-lstatic=webrouting','-o',w/'librouting_abi.rlib',
        env=dict(os.environ,BINDINGS=str(w/'observed.rs')))
    return tree

def integrate(w,rust,run,stage,clean,full):
    from seam_faults import ENTRIES, replace_answers
    if full:
        replace_answers(w,run,stage)
    tree=prepare(w,rust,run)
    trace=w/'trace.tsv'
    trace.write_text('')
    env=dict(os.environ,WEB_ROUTING_DIR=str(w),WEB_ROUTING_TRACE=str(trace),
             CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(w/'linked-target'),RUST_TEST_THREADS='2')
    env['NODE_OPTIONS']='--require="'+str(Path("oracle/tempdir.cjs").resolve())+'"'
    base=['cargo' ,'test','--offline','--locked','--no-fail-fast','-p']
    if platform.system()=='Darwin':
        base=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+base
    cmds=[('routing',['exact-static-web','--lib','--','routes::','route_tests::']),
          ('requests',['exact-static-web','--test','route_requests','--test','routed_items','--','--include-ignored']),
          ('cold',['exact-static-web','--lib','--','--ignored','cold_transport_selection']),
          ('shell',['exact-static-web','--lib','--','--ignored','route_shell_builds_one_document_per_pattern']),
          ('dependent',['exact-web-routes-check'])]
    if full:
        cmds.append(('web',['exact-static-web']))
    cmds.append(('walk',['exact-static-web','--lib','--','--ignored','route_publication_walk']))
    bad=[]
    for key,args in cmds:
        cmd=base+args
        print('running',key,flush=True)
        stage['commands'].append(' '.join(cmd))
        trace.write_text('')
        if key=='requests':
            site=w/'linked-site'
            if site.exists(): shutil.rmtree(site)
            env['EXACT_ROUTE_REQUESTS_OUT']=str(site)
        else:
            env.pop('EXACT_ROUTE_REQUESTS_OUT',None)
        log=w/(key+'.log')
        with log.open('w') as f:
            code=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        text=log.read_text()
        counts=totals(text)
        calls=Counter()
        for line in trace.read_text().splitlines():
            calls[line.split('\t')[-2]]+=1
        assert any(k.startswith('web_') for k in calls) or not counts, key
        stage[key]=dict(counts,exit=code,calls=dict(calls))
        if key=='routing' and counts:
            missing=[name for name in ENTRIES if not calls[name]]
            if missing:raise RuntimeError('no linked completion for '+str(missing))
        if key=='web' and counts:
            from reach import library
            stage[key]['no_routing_call']=library(text,trace)
        print(key,stage[key],flush=True)
        (w/'results.json').write_text(json.dumps(stage,indent=2))
        if code or not counts.get('passed') or not calls:
            bad.append(key)
            d=Path('oracle/failures')
            d.mkdir(exist_ok=True)
            detail=re.sub(r'(?m)^test .*? \.\.\. (ok|ignored.*)\n','',text)
            (d/(key+'.txt')).write_text(clean(detail))
            if not counts: break
    if 'requests' in stage:
        from publication import control
        control(w,rust,stage,clean)
    if full and 'web' in stage and 'dependent' in stage:
        stage['stock']=run_stock(w,rust,clean)
        unmatched=compare(w,stage['stock'],stage)
        stage['matching_failures']=[key for key in bad if key in stage['stock'] and stage[key]['matches_stock']]
        stage['unmatched']=sorted(set(unmatched)|set(bad).difference(stage['stock']))
    stage['complete']=full and not bad
    stage['suite_failures']=bad
    if stage.get('unmatched',bad):
        raise RuntimeError('unmatched integration: '+str(stage.get('unmatched',bad)))

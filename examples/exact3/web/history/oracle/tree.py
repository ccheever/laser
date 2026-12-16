from pathlib import Path
import json, os, shutil, subprocess, re
env=os.environ
work=Path(env['TMPDIR'])
tree=work/'probe-tree'
rust=Path(env['RUST_TREE'])

def restore():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for f in (rust/'web/src').glob('*.rs'):
        dest=tree/'web/src'/f.name
        if f.read_bytes()!=dest.read_bytes(): shutil.copy2(f,dest)
    shutil.copy2(rust/'web/build.rs',tree/'web/build.rs')
    for name in ['lib.rs','routes.rs']:
        assert (tree/'web/src'/name).read_bytes()==(rust/'web/src'/name).read_bytes()

def add(file,s):
    with (tree/'web/src'/file).open('a') as f: f.write('\n'+s+'\n')

def collect(run,generate=False):
    restore()
    add('lib.rs','mod history_input {\n'+Path('oracle/adapter/input.rs').read_text()+'\n}')
    add('web_settings.rs',Path('oracle/adapter/settings.rs').read_text()+Path('oracle/shape.rs').read_text())
    add('route_scroll.rs',Path('oracle/adapter/scroll.rs').read_text())
    scroll=(rust/'web/src/route_scroll.rs').read_text()
    svg=scroll[scroll.index('    let svg ='):scroll.index('    let runtime = select_template(&runtime, "split-decl"')]
    add('route_scroll.rs',Path('oracle/scroll.rs').read_text().replace('// SVG',svg))
    split=(rust/'web/src/route_split.rs').read_text()
    modal=split[split.index('    let has_modal ='):split.index('    let mut source = include_str!("route-split.js")')]
    add('route_split.rs',Path('oracle/adapter/split.rs').read_text()+Path('oracle/split.rs').read_text().replace('// MODAL',modal))
    kept=(rust/'web/src/route_kept.rs').read_text()
    note=kept[kept.index('    let mut message ='):kept.index('    let mut note =')].replace('crate::route_scroll::path_rules(plan).is_some()','dev')
    add('route_kept.rs',Path('oracle/adapter/kept.rs').read_text()+'\n'+Path('oracle/kept.rs').read_text().replace('// NOTE',note))
    # Take the two private statements verbatim, with the same plan and slots.
    raw=(rust/'web/src/route_instances.rs').read_text()
    depth=raw[raw.index('    let reached ='):raw.index('    if !plan.facts.flat_view.get()')]
    locals_=raw[raw.index('    let locals ='):raw.index('    if locals {')]
    pairs=re.findall(r'\(\s*("[^"]*"),\s*("[^"]*"),?\s*\)',raw[raw.index('    let runtime = if framed_slots'):raw.index('    let route_enabled')])
    assert len(pairs)==4,pairs
    hooks='\n'.join(f'record(9,{i},"",concat!({a},"\\0",{b}).to_string());' for i,(a,b) in enumerate(pairs))
    add('route_instances.rs',Path('oracle/adapter/instances.rs').read_text()+'\n'+Path('oracle/instances.rs').read_text().replace('// HOOKS',hooks).replace('// DEPTH',depth).replace('// LOCALS',locals_))
    tab=(rust/'web/src/tab_keys.rs').read_text()
    guards=tab[tab.index('    let mut guarded ='):tab.index('    for (id, node)')]
    add('routes.rs',Path('oracle/probe.rs').read_text().replace('// GUARDS',guards).replace('// PLAN_CASES',Path('oracle/plan_cases.rs').read_text()+(Path('oracle/plan_generated.rs').read_text() if generate else '')).replace('// PERSIST',Path('oracle/persist.rs').read_text()))
    if generate:
        # Keep the generated unsafe wrappers outside the forbid(unsafe_code) crate.
        run('rustc','--edition=2021','--crate-type=rlib','--crate-name','history_bindings',
            '-O','-L','native='+str(work),'-l','static=history',work/'history.rs','-o',work/'libhistory_bindings.rlib')
    args=['cargo','rustc','--offline','--locked','-p','exact-static-web','--lib','--profile','test','--message-format=json']
    if generate: args+=['--','--extern','history_bindings='+str(work/'libhistory_bindings.rlib')]
    # Resolve both the test binary and shape dependencies from this exact build.
    artifacts=run(*args,cwd=tree)
    (work/'probe-artifacts.jsonl').write_text(artifacts)
    exe=probe_executable()
    trace=work/'calls.tsv'
    trace.write_text('')
    log=run(exe,'history_vectors','--nocapture',cwd=tree/'web',env=dict(env,HISTORY_TRACE=str(trace)))
    assert '1 passed' in log
    print(log[:250])
    lines=trace.read_text().splitlines(keepends=True)
    # Single-part answers come from the very same Rust calls as the
    # tab and fragment vectors. Add only the transport header here.
    for line in list(lines):
        name,m,data,answer=line.rstrip('\n').split('\t')
        if name=='tab_emit' and m.endswith(',1'):
            args='3,1,1,0,'+m
            carry=0
        elif name=='fragment_href':
            args='2,1,1,0'
            carry=1+int(answer[:2],16)
            answer=answer[2:]
        else: continue
        header=(len(data)//2).to_bytes(4,'little')+carry.to_bytes(4,'little')
        lines.append(f'history_part\t{args}\t{data}\t{header.hex()}{answer}\n')
    return ''.join(sorted(set(lines)))

def probe_executable():
    artifacts=(work/'probe-artifacts.jsonl').read_text()
    exe,=[x['executable'] for x in map(json.loads,artifacts.splitlines())
          if x.get('executable') and x['target']['name']=='exact_static_web' and x['profile']['test']]
    return exe

def generated_plans(run):
    result=work/'plan-cases.json'
    result.unlink(missing_ok=True)
    log=run(probe_executable(),'history_generated','--nocapture',
        cwd=tree/'web',env=dict(env,HISTORY_PLAN_RESULT=str(result)))
    assert '1 passed' in log
    data=json.loads(result.read_text())
    assert data['per_entry']>=1000000
    print(data,flush=True)
    return data

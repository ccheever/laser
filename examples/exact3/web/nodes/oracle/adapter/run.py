"""Replace only claimed bodies in a scratch copy. Run original tests without edits."""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

env=os.environ
work=Path(env['TMPDIR'])
root=work/'integration'
target=Path(env['RUST_TREE'])
here=Path(__file__).resolve().parent
def read(name):
    return (here/(name+'.rs')).read_text()

def setup():
    if root.exists(): shutil.rmtree(root)
    shutil.copytree(target,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    refresh()

def refresh():
    subprocess.run(['rustc','--crate-name','webnodes_k','--edition=2021','--crate-type=rlib','-O',
        work/'webnodes.rs','-L','native='+str(work),'-lstatic=nodes','-o',work/'libwebnodes_k.rlib'],check=True)
    patch()

def patch():
    build=root/'web/build.rs'
    for name in ('build.rs','src/lib.rs','src/props.rs','src/nodes.rs','src/idref.rs'):
        shutil.copy2(target/'web'/name,root/'web'/name)
    source=build.read_text()
    assert 'fn main() {' in source
    build.write_text(source.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("WEB_NODES_WORK"));
    println!("cargo:rerun-if-changed={}/libwebnodes_k.rlib", env!("WEB_NODES_WORK"));'''))
    src=root/'web/src'
    shutil.copyfile(here.parents[2]/'shared/adapter/plan_view.rs',src/'plan_view.rs')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\n'+read('host'))
    nodes=src/'nodes.rs'
    text=nodes.read_text()
    text=text[:text.index('/// Specialise the live DOM')]+read('runtime')+text[text.index('/// Element selection is fixed'):]
    text=text[:text.index('fn hook(text:')]+text[text.index('pub(crate) fn extra_attributes'):]
    text=text[:text.index('pub(crate) fn heading_tag')]+read('nodes')+text[text.index('fn changing_control_membership('):]
    text=text[:text.index('pub(crate) fn needs_control(')]+read('controls')+text[text.index('// Extract immutable plan'):]
    nodes.write_text(text[:text.rindex('pub(crate) fn extra_attributes')])
    props=src/'props.rs'
    text=props.read_text()
    for start,end in [('pub(crate) fn offsets(', 'pub(crate) fn accepts('),
                      ('pub(crate) fn data_name(', 'pub(crate) fn omitted('),
                      ('pub(crate) fn record_hero_preload(', 'fn alert_targets('),
                      ('#[rustfmt::skip]','pub(crate) fn editor_scope'),
                      ('pub(crate) fn omitted','// Compare with the last request'),
                      ('pub(crate) fn editor_scope','pub(crate) const ACTIVE_SITE_WORD'),
                      ('/// Sources from app data','/// Maps internal'),
                      ('pub(crate) fn image_runtime','pub(crate) const RASTER_TINT'),
                      ('/// Shared default','/// Record up to 2'),
                      ('/// Maps internal','pub(crate) fn has_prop')]:
        text=text[:text.index(start)]+text[text.index(end):]
    text=text[:text.index('pub(crate) fn viewport_meta(')]+read('viewport')+text[text.index('pub(crate) fn attribute_at('):]
    start=text.index("    if matches!(\n        disposition(id)",text.index("fn attribute_with_plan("))
    text=text[:start]+read('attribute')+text[text.index('/// A live row uses native',start):]
    start=text.index('        let target_lit = binding(')
    text=text[:start]+'''        let target_lit = direct_string(plan, site, PropId::Target);
'''+text[text.index('        let has_rel =',start):]
    props.write_text(text+'\n'+read('props'))
    ids=src/'idref.rs'
    text=ids.read_text()
    text=text[:text.index('fn parent_arms(')]+text[text.index('pub(crate) fn repeated_site'):]
    text=text[:text.index('#[derive(PartialEq, serde::Deserialize)]')]+text[text.index('pub(crate) fn share_dialog_copies'):]
    text=text[:text.index('    for key_value in')]+read('keyed')+text[text.index('fn possible_id'):]
    text=text[:text.index('pub(crate) fn instance_id')]+read('idref')+text[text.index('fn route_owner'):]
    text=text[:text.index('    pub(crate) fn concat(left: Option')]+text[text.index('    fn could_be'):]
    text=text[:text.index('fn possible_id(')]+read('resolver')+text[text.index('/// A constant expansion'):]
    text=text[:text.index('fn unique_constant(plan: &Plan')]+text[text.index('fn dialog_copy('):]
    text=text[:text.index('fn route_owner(')]+text[text.index('fn id_scope('):]
    start=text.index('name.starts_with(prefix) && name.ends_with(suffix)')
    ids.write_text(text[:start]+'''crate::webnodes_k::ffi::web_nodes_edges(
        name.as_bytes(),prefix.as_bytes(),suffix.as_bytes(),false).unwrap()'''+text[text.index(',',start):])
    for file in ['src/nodes_tests.rs','src/regressions_tests.rs','tests/nodes.rs','tests/wprops.rs','tests/support/wprops-test.rs']:
        assert (target/'web'/file).read_bytes()==(root/'web'/file).read_bytes()

def suites():
    result={}
    cases=[('group',['exact-static-web','--lib','--','--include-ignored','nodes_tests::','regressions_tests::','projection::props::publisher_data_names_are_reserved']),
           ('nodes',['exact-static-web','--test','nodes','--test','wprops','--','--include-ignored']),
           ('dependent',['exact-web-routes-check'])]
    if 'full' in sys.argv: cases.append(('web',['exact-static-web']))
    if 'observe' in sys.argv: cases=cases[:1]
    tmp=Path(env['LANE_ROOT'])/'scratch/t' if 'LANE_ROOT' in env else work
    tmp.mkdir(parents=True,exist_ok=True)
    # routes/check.rs writes URL comparisons relative to its manifest,
    # independently of Cargo's configured build directory.
    (root/'target').mkdir(exist_ok=True)
    for name,args in cases:
        if 'resume' in sys.argv and name not in sys.argv[2:]: continue
        calls=work/(name+'.trace')
        calls.write_bytes(b'')
        cmd=['cargo','test','--locked','--offline','--no-fail-fast','-p']+args
        log=work/(name+'.log')
        print(cmd,flush=True)
        options=dict(env,CARGO_NET_OFFLINE='true',TMPDIR=str(tmp.resolve()),WEB_NODES_WORK=str(work),
                     NODES_TRACE=str(calls),EXACT_NODES_CASES=str(work/'cases.json'))
        if name=='web':
            options['RUST_TEST_THREADS']='1'
            options['NODES_PREVIOUS_RUSTC_WRAPPER']=env.get('RUSTC_WRAPPER','')
            options['RUSTC_WRAPPER']=str(here/'locked.py')
            options['NODE_OPTIONS']=(env.get('NODE_OPTIONS','')+' --import='+(here/'tmp.mjs').as_uri()).strip()
        with log.open('w') as output:
            code=subprocess.call(cmd,cwd=root,stdout=output,stderr=subprocess.STDOUT,env=options)
        text=log.read_text(errors='replace')
        counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
        stats=dict(zip(['passed','failed','ignored'],[sum(map(int,x)) for x in zip(*counts)]))
        stats.update(command=' '.join(cmd),exit=code,calls=len(calls.read_text().splitlines()))
        if code:
            stats['failures']=sorted(set(re.findall(r'^test (.*?) \.\.\. FAILED$',text,re.M)))
        if code or not stats.get('passed') or not stats['calls']:
            stats['error']=text[-2400:].replace(str(work),'$TMPDIR')
        result[name]=stats
        print(stats,flush=True)
        if name=='group' and not code:
            from cases import observe
            executable=re.search(r'Running unittests src/lib.rs \((.+)\)',text).group(1)
            stats['individual']=observe((root/executable).resolve(),work)
        if name=='nodes' and not code:
            from cases import standalone
            stats['individual']=standalone(work)
        (work/((name+'.json') if 'resume' in sys.argv else 'individual.json' if 'observe' in sys.argv else 'integration.json')).write_text(json.dumps(result,indent=2)+'\n')
    return any('error' in s for s in result.values())

if __name__=='__main__':
    if 'observe' in sys.argv or 'resume' in sys.argv: sys.exit(suites())
    if 'refresh' in sys.argv:
        refresh()
    else:
        setup()
    if 'prepare' not in sys.argv: sys.exit(suites())

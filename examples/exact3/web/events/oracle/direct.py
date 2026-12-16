"""Compare the complete adapters and the original implementations in one process."""
import json, os, re, shutil
from pathlib import Path

def public_entries(source):
    return re.findall(r'pub\((?:crate|super)\) (?:const )?fn (\w+)\(',source)

def direct(root,work,run,measure=False):
    tree=work/'dual'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    original=root/'web/src'
    for name in ('press_rows','press_haptic','shortcuts','tooltip'):
        assert (src/(name+'.rs')).read_bytes()==(original/(name+'.rs')).read_bytes()
    faults={
      'press_rows':{'press_rows':'PressRows{manifest:String::new(),sources:Default::default(),aliases:false,single:false}'},
      'press_haptic':{'install':'String::new()','marker':'None','publish':'()'},
      'shortcuts':{'read':'Ok(None)','publish':'()'},
      'tooltip':{'from_manifest':'Ok(Self([0;8]))','publish':'()'}}
    for module,entries in faults.items():
        assert set(entries)==set(public_entries((original/(module+'.rs')).read_text())),module
    faults['commands']={'reaches_command':'false'}
    faults['destructive']={'uses_ink':'crate::projection::props::destructive::uses_ink(plan,site)'}
    faults['focus']={'validate':'crate::focus::validate(p,from,id,command)','reachable':'crate::focus::reachable(p,site)'}
    event_src=(original/'events.rs').read_text()
    probe="""
#[cfg(test)]
pub(crate) fn probe_runtime(ks: &[EventKind], multi: bool, input: bool, owned: bool,
    routed: bool, hooks: &crate::control_emission::RowHooks) -> String {
    runtime_for(ks, multi, input, owned, routed, hooks)
}
""" if not measure else ""
    adapted=Path('oracle/adapter/events.rs').read_text()
    faults['events']={}
    for name in public_entries(event_src):
        params=adapted.split('fn '+name+'(')[1].split(') ->')[0]
        args=re.findall(r'(\w+)\s*:\s*[^,]+',params)
        faults['events'][name]='crate::events::'+name+'('+','.join(args)+')'
    def put(path,text):
        if not path.exists() or path.read_text()!=text:path.write_text(text)
    put(src/'events.rs',event_src+probe)
    for module,entries in faults.items():
        code=Path('oracle/adapter',module+'.rs').read_text()
        if module=='events':
            code=code.replace('#[path = "event_view.rs"]\npub(crate) mod event_view;', 'use crate::event_view;')
            code=code.replace('#[path = "reach.rs"]\npub(crate) mod reach;', 'use crate::events::reach;')
            enums='use crate::events::{Attachment,Carried,Lowered,Disposition}; use exact_plan::{EventKind,Plan};\n'
            for name,const in [('Attachment','ATTACHMENTS'),('Carried','CARRIED')]:
                variants=re.findall(r'    (\w+),',event_src.split('enum '+name+' {')[1].split('}')[0])
                enums+='const '+const+': &['+name+']=&['+','.join(name+'::'+x for x in variants)+'];\n'
            code=enums+code+probe
        if module=='destructive':
            code=code.split('pub(crate) fn live(')[0].replace('use super::literal;', 'use crate::projection::props::literal;')
        if module=='commands':
            # Run the installed code verbatim up to the Selection cache,
            # which is typed to the original publisher in this binary.
            code='extern crate event_bindings as k; use crate::plan::Plan; use exact_plan::Code;\n'+code[code.index('fn command_roots('):code.index("pub(crate) fn selected<")]
        if module=='tooltip':code+='\n'+Path('oracle/adapter/value.rs').read_text()
        if module=='shortcuts':code=code.replace('crate::tooltip::decode','super::tooltip::decode')
        if module=='press_haptic' and not measure:
            pos=code.index('{',code.index('fn install('))+1
            code=code[:pos]+'\n if super::skipped("rust.install") {return crate::press_haptic::install(args); }\n'+code[pos:]
        for name,answer in (() if measure else entries.items()):
            start=code.index('{',code.index('fn '+name+'('))+1
            code=code[:start]+'\n if super::skipped("'+module+'.'+name+'") {return '+answer+';}\n'+code[start:]
        put(src/('event_'+module+'.rs'),code)
    put(src/'event_direct.rs',Path('oracle/page_bench.rs' if measure else 'oracle/direct.rs').read_text()+('' if measure else Path('oracle/event_direct.rs').read_text()))
    put(src/'event_view.rs',Path('../shared/adapter/plan_view.rs').read_text())
    put(src/'lib.rs',(original/'lib.rs').read_text()+'\n#[cfg(test)] mod event_view;\n#[cfg(test)] mod event_direct;\n')
    os.environ['EVENT_LIB_DIR']=str(work)
    os.environ.pop('EVENT_BYPASS',None)
    os.environ.pop('EVENT_ANSWER',None)
    # Use a distinct Cargo build-script target so a previous stock
    # publisher cannot supply its link search paths.
    put(tree/'web/Cargo.toml',(root/'web/Cargo.toml').read_text().replace('[package]','[package]\nbuild = "direct_build.rs"'))
    put(tree/'web/direct_build.rs',(root/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("EVENT_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libevent_bindings.rlib",env!("EVENT_LIB_DIR"));'''))
    flags=['--config','profile.test.package.exact-static-web.opt-level=3'] if measure else []
    def compile_test(*opts):
        result=run('env',*opts,'cargo','test','--offline','--locked','-p','exact-static-web','--lib','--no-run','--jobs','1',
                   '--message-format=json-render-diagnostics',*flags,cwd=tree)
        binary,=[item['executable'] for item in map(json.loads,result.splitlines())
                 if item.get('executable') and item['target']['name']=='exact_static_web']
        return binary
    binary=compile_test()
    if measure:
        return json.loads(run('python3','-B','oracle/page_measure.py',binary,tree))
    normal=[binary,'--exact','event_direct::adapters','--nocapture']
    log=run(*normal,cwd=tree)
    assert '1 passed' in log
    observed={}
    for entry,fn in re.findall(r'KCALL ([\w.]+) (web_\w+)',log):
        observed.setdefault(entry,[]).append(fn)
    assert {module+'.'+name for module,entries in faults.items() for name in entries} <= observed.keys()
    # The original implementation returns exactly the expected bytes.
    # Only the runtime call assertion may reject this substitution.
    output=run('env','EVENT_BYPASS=rust.install',*normal,cwd=tree,fail=True)
    missing='missing K call press_haptic.install web_events_install'
    assert '1 failed' in output and missing in output,output
    rejected=[]
    for module,entries in faults.items():
        for name in entries:
            entry=module+'.'+name
            output=run('env','EVENT_BYPASS='+entry,*normal,cwd=tree,fail=True)
            assert '1 failed' in output,entry
            if module in ('events','focus','destructive'):
                assert 'missing K call '+entry+' ' in output,output
            rejected.append(entry)
    altered=[]
    for entry in rejected:
        output=run('env','EVENT_ANSWER='+entry,*normal,cwd=tree,fail=True)
        assert '1 failed' in output and 'altering K answer ' in output, (entry,output[-500:])
        assert 'missing K call' not in output and 'K trap' not in output, (entry,output[-500:])
        altered.append(entry)
    result=run(binary,'--exact','event_direct::routes','--nocapture',cwd=tree)
    count=int(re.search('routes compared (\\d+)',result)[1])
    assert count>=1000000
    result=run(binary,'--exact','event_direct::gestures','--nocapture',cwd=tree)
    gestures=int(re.search('gestures compared (\d+)',result)[1])
    controls=int(re.search('controls (\d+)',result)[1])
    assert min(gestures,controls)>=1000000
    emitters={}
    for config,opts in [('normal',[]),('audit',['EXACT_CONTROL_AUDIT=1'])]:
        exe=compile_test(*opts) if opts else binary
        log=run('env',*opts,exe,'--exact','event_direct::emitters','--nocapture',cwd=tree)
        assert '1 passed' in log
        audit,n,m=re.search(r'audit=(true|false) runtime and row_wire (\d+) arguments (\d+)',log).groups()
        assert (audit=='true')==bool(opts)
        emitters[config]=dict(runtime=int(n),row_wire=int(n),arguments=int(m))
    return dict(altered=altered,emitters=emitters,gestures=gestures,controls=controls,routes=count,rejected=rejected,observed=observed,original_rejected=missing)

def verify_calls(result):
    assert result['altered']==result['rejected']
    for config in ('normal','audit'):
        counts=result['emitters'][config]
        assert counts['runtime']==counts['row_wire']>=60000 and counts['arguments']>=32
    required = {
        'press_rows.press_rows': {'press_map'},
        'press_haptic.marker': {'attribute','effect','cues'},
        'press_haptic.publish': {'haptic'},
        'press_haptic.install': {'install'},
        'shortcuts.read': {'policy','shortcuts_used'},
        'shortcuts.publish': {'chords'},
        'shortcuts.refusal': {'policy'},
        'tooltip.from_manifest': {'policy'},
        'tooltip.publish': {'tooltip_part'},
        'tooltip.refusal': {'policy'},
    }
    for entry, functions in required.items():
        expected = {'web_events_'+fn for fn in functions}
        assert expected <= set(result['observed'][entry]), entry
        if not entry.endswith('.refusal'):
            assert entry in result['rejected'], entry
    assert {'web_commands_walk','web_commands_resources'} <= set(result['observed']['commands.reaches_command'])
    assert 'commands.reaches_command' in result['rejected']
    for entry,name in [('focus.validate','web_focus_next'),('focus.reachable','web_focus_path'),('destructive.uses_ink','web_events_ink_view')]:
        assert entry in result['rejected'] and name in result['observed'][entry]
    assert result['original_rejected']=='missing K call press_haptic.install web_events_install'
    assert result['routes']>=1000000 and min(result['gestures'],result['controls'])>=1000000
    for name in public_entries((Path(os.environ['RUST_TREE'])/'web/src/events.rs').read_text()):
        entry='events.'+name
        assert result['observed'][entry] and entry in result['rejected'], entry

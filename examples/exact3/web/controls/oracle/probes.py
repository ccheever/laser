"""Compile private reference methods unchanged with only their closed dependencies."""
from pathlib import Path
import re,json,os,subprocess

def routine(s,name):
    m=re.search(r'(?m)^( *)(?:pub(?:\(\w+\))? )?fn '+name+r'(?:<|\()',s)
    return s[m.start():s.index('\n'+m[1]+'}',m.end())+len(m[1])+2]+'\n'

def reference(work,rust,run):
    web=rust/'web/src'
    folder=web/'control'
    control=(web/'control.rs').read_text()
    emission=(folder/'emission.rs').read_text()
    facts=(folder/'facts.rs').read_text()
    text=(folder/'text.rs').read_text()
    admission=(folder/'admission.rs').read_text()
    rules=json.loads((folder/'admission.json').read_text())
    definitions=['#![allow(dead_code,unused_imports)]',
        'use std::{borrow::Cow, collections::BTreeMap};',
        'mod events {'+routine((web/'events.rs').read_text(),'replace_once')+'}',
        'mod reach {pub struct EdgeMargin;}',
        'const AUDIT:bool=option_env!("EXACT_CONTROL_AUDIT").is_some();',
        routine(emission,'owned'),routine(emission,'parts'),
        emission[emission.index('pub(crate) struct RowHooks'):emission.index('impl RowHooks {')].replace('crate::events::reach','crate::reach'),
        control[control.index('const OBSERVED_INPUT'):control.index('pub(crate) fn textarea_markup')],
        control[control.index('#[derive(Clone, Default)]\npub(crate) struct Hooks'):control.index('pub(crate) fn activate(')],
        '#[derive(Default)] struct ColdControls {mounted_reader:bool,mounted:bool}',
        routine(control,'pick'),routine(control,'compact_parts'),
        'mod facts {use super::*;'+routine(facts,'tested')+facts[facts.index('impl Hooks {'):]+'}',
        'impl Hooks {','fn shared_activation(&self,_:bool)->Result<String,String>{unreachable!()}']
    for name in ['range_paint','write_value','event_dispatch','activates_early','text_reader_only',
                 'editor_input','retire_ime','stage','local_queue','remember_restoration','accepted_input','row_record']:
        definitions.append(routine(control,name))
    definitions.extend(['}', 'mod text {'+text[text.index('use super'):].replace('include_str!("','include_str!("'+str(folder)+'/')+'}',
        '#[path='+json.dumps(str(folder/'ordinary.rs'))+'] mod ordinary;',
        Path('oracle/adapter/flags.rs').read_text(),
        'mod exact_diag {pub struct Range {pub file:String,pub line:usize,pub column:usize}}',
        "struct Rule<'a>{class:&'a str,clause:Option<&'a str>,awaited:bool}",
        "struct Decision{class:&'static str,awaited:Option<&'static str>,clause:Option<&'static str>}",
        routine(admission,'notes'),routine(admission,'decide')])
    for name in ['AWAITED','WRITER_ABSENT','REBUILD']:
        definitions.append(re.search(r'const '+name+r': [^\n]+',admission)[0])
    values=[]
    for r in rules:
        clause='Some('+json.dumps(r['clause'])+')' if 'clause' in r else 'None'
        values.append('Rule{class:'+json.dumps(r['class'])+',clause:'+clause+',awaited:'+str(r.get('awaited',False)).lower()+'}')
    definitions.append('const RULES:[Rule;17]=['+','.join(values)+'];')
    names=re.findall(r'self\.(\w+)',Path('oracle/adapter/flags.rs').read_text().split('];')[0])
    fields=[f'{name}:bits & (1u64<<{i})!=0' for i,name in enumerate(names) if name not in ['text_node','gesture_keys']]
    definitions.append('fn state(bits:u64)->Hooks{Hooks{'+','.join(fields)+',..Hooks::default()}}')
    definitions.append(Path('oracle/probes.rs').read_text())
    file=work/'reference.rs'
    file.write_text('\n'.join(definitions))
    rows=[]
    for audit in [False,True]:
        settings=dict(os.environ)
        if audit: settings['EXACT_CONTROL_AUDIT']='1'
        else: settings.pop('EXACT_CONTROL_AUDIT',None)
        run('rustc','-O','--edition=2021',file,'-o',work/'probes',env=settings)
        rows.extend(run(work/'probes').splitlines())
    return ''.join(row+'\n' for row in sorted(set(rows)))

def generated(work,run):
    body=(work/'reference.rs').read_text().split('fn main()')[0]
    body+=routine(Path('oracle/needs.rs').read_text(),'kind_code')
    file=work/'generated.rs'
    file.write_text(body+Path('oracle/generated.rs').read_text())
    run('rustc','--edition=2021','-O',file,'-L',work,'-lstatic=controls','-o',work/'generated',
        env=dict(os.environ,BINDINGS=str(work/'controls.rs')))
    return json.loads(run(work/'generated'))

def writers(work,rust,run):
    reference(work,rust,run)
    source=(work/'reference.rs').read_text().split('fn main()')[0]
    source+=routine(Path('oracle/adapter/hooks.rs').read_text(),'grown')
    source+=routine(Path('oracle/adapter/hooks.rs').read_text(),'written')
    source+=Path('oracle/writers_bench.rs').read_text()
    src=work/'writers.rs'
    src.write_text(source)
    run('rustc','--edition=2021','-O',src,'-L',work,'-lstatic=controls','-o',work/'writers')
    return work/'writers'

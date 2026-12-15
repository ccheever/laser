from pathlib import Path
import re
import shutil
import os
import subprocess


def install(rust,work,abi,parts):
    tree = work/'integrated'
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True,
                        ignore=shutil.ignore_patterns('.git','.lake','target'))
    package = tree/'engine/core-engine'
    source = package/'src/style_snapshot'
    original = rust/'engine/core-engine/src/style_snapshot'
    for file in original.glob('*.rs'):
        shutil.copy(file,source/file.name)
    binding = package/'snapshot-abi'
    binding.mkdir(exist_ok=True)
    (binding/'Cargo.toml').write_text("""[package]
name = "snapshot-abi"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    crate = ''
    build = 'fn main() {\n    println!("cargo:rustc-link-search=native={}",env!("SNAPSHOT_ABI"));\n'
    for part in parts:
        name = 'snapshot_'+part
        shutil.copy(abi/(name+'.rs'),binding/(name+'.rs'))
        crate+=f'pub mod {part} {{ include!("{name}.rs"); }}\n'
        build+=f'    println!("cargo:rustc-link-lib=static={name}");\n'
        build+=f'    println!("cargo:rerun-if-changed={{}}/lib{name}.a",env!("SNAPSHOT_ABI"));\n'
    (binding/'lib.rs').write_text(crate)
    (binding/'build.rs').write_text(build+'}\n')
    manifest=package/'Cargo.toml'
    text=(rust/'engine/core-engine/Cargo.toml').read_text().replace(
        '[dependencies]','[dependencies]\nsnapshot-abi = { path = "snapshot-abi" }')
    manifest.write_text(text)
    text=(rust/'Cargo.lock').read_text()
    at=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(text[:at]+'\n "snapshot-abi",'+text[at:]+
                                   '\n[[package]]\nname = "snapshot-abi"\nversion = "0.1.0"\n')
    index=source/'index.rs'
    body=index.read_text()
    body=body[:body.index('        let mut root_items')]+Path('oracle/adapter/index.rs').read_text()+body[body.index('        let mut steps_by_code'):]
    if 'code' in parts:
        body=(body[:body.index('        let mut steps_by_code')]+'        let n = plan.derives.len();\n'
              +Path('oracle/adapter/adapter_constants.rs').read_text()
              +Path('oracle/adapter/cache.rs').read_text()+body[body.index('        let const_derives'):])
        body=body[:body.index('    pub(super) root_children')]+ '    groups: Vec<Vec<ChildItem>>,\n'+body[body.index('    pub(super) each_by_parent'):]
        body=body[:body.index('            root_children,')]+ '            groups,\n'+body[body.index('            each_by_parent,'):]
        body=body.replace('HashMap<ArmsId, Vec<SlotsId>>','Vec<Vec<SlotsId>>')
        body=body.replace('HashMap<(u32, u32), Option<HashMap<String, Value>>>','Directory<Option<SnapshotKeys>>')
        body=body.replace('HashMap<(u32, u32), ', 'Directory<').replace('HashMap::new()', 'Directory::new()')
        body=body.replace('Plan, RegionKind, RegionsId','Plan, RegionsId').replace('use std::collections::HashMap;', '').replace('use exact_plan::bytecode::{instructions, Instruction};','')
        start=body.index('        if let Some(p) = parent')
        body=body[:start]+Path('oracle/adapter/read_index.rs').read_text()+body[body.index('    /// Match the exact bytecode'):]
        body=(body[:body.index('        let mut cache = self.pk_indices')]
              +Path('oracle/adapter/lookup.rs').read_text()+Path('oracle/adapter/steps.rs').read_text()
              +body[body.index('\n#[test]'):])
    if 'helpers' in parts and 'viewport' in parts:
        shutil.copy('oracle/adapter/adapter_helpers.rs',source/'helpers.rs')
        shutil.copy('oracle/viewport.rs',source/'viewport.rs')
    index.write_text(body+'\n'+Path('oracle/rows.rs').read_text())
    if {'builder','snapshot','harness'}.issubset(parts):
        attach(source)
    os.environ['SNAPSHOT_ABI']=str(abi)
    return tree


def attach(source):
    def snippet(name):
        return Path('oracle/adapter/'+name+'.rs').read_text()

    def splice(text, start, end, new):
        i=text.index(start)
        return text[:i]+new+text[text.index(end,i):]

    f=source/'mod.rs'
    text=splice(f.read_text(),'fn frames_to_steps','impl DevStyleSnapshot',snippet('frames'))
    text=splice(text,'fn decode_tuple_modes','impl<const DATA:',snippet('modes'))
    text=splice(text,'    fn frames(&self)',"impl Scope for DevScope",snippet('scope'))
    text=splice(text,'    fn cut(&self','/// Snapshot node id',snippet('locals'))
    text=splice(text,'        for (key, core_nodes) in core_entries','        if !live_overrides.is_empty()',snippet('pairs'))
    f.write_text(text)

    f=source/'builder.rs'
    text=splice(f.read_text().replace('slots_by_owner.get(&arm)','slots_by_owner.get(arm.0 as usize)'), 'let idx = if matches!(subject' ,'if let Some(arm)', '''let tag = if matches!(subject, Value::Bool(true)) { 1 } else { 2 };
                let idx = snapshot_abi::builder::ce_snapshot_arm(1,tag).unwrap() as usize;
                ''')
    text=splice(text,'let (idx, bound) = match subject','if let Some(arm)', '''let (tag, bound) = match subject {
                    Value::Option(Some(v)) => (3,Some((*v).clone())),
                    Value::Option(None) => (4,None),
                    _ => (6,None),
                };
                let idx = snapshot_abi::builder::ce_snapshot_arm(2,tag).unwrap();
                if idx == u32::MAX { return; }
                let idx = idx as usize;
                ''')
    f.write_text(text.replace('items.len().min(32)',
        'snapshot_abi::builder::ce_snapshot_list_cap(items.len() as u32).unwrap() as usize'))

    f=source/'harness.rs'
    text=f.read_text()
    for function,resolve,diagnostic in [
        ('dispatch_node_event','self.view.numbers.resolve(&session.reader(), node)','"unknown node {node}"'),
        ('dispatch_test_id_event','session.target(test_id)','"unknown testId `{test_id}`"')]:
        new=snippet('dispatch').replace('RESOLVE',resolve).replace('DIAGNOSTIC',diagnostic).replace('FUNCTION','ce_'+function)
        text=splice(text,'        let slot = {','\n    }',new)
    text=text.replace('let routed = ROUTES && self.plan.router.is_some_and(|s| changed.contains(&s));',
        '''let routed = snapshot_abi::harness::ce_dispatch_node_event_args(true,true,true,true,
            ROUTES,self.plan.router.is_some_and(|s| changed.contains(&s))).unwrap() == 8;''')
    text=text.replace('let mut any_routed = false;', 'let mut batch = [0u32;10];')
    text=text.replace('let mut any_reset = false;', 'let mut handles = Vec::new();')
    text=splice(text,'            if at > now','            let session = self.session.as_mut()', '''            let (tag, head) = match due {
                exact_core_plan::Due::Then(i) => (0,i as u32),
                exact_core_plan::Due::Queue(i) => (1,i as u32),
                _ => (2,0),
            };
            if snapshot_abi::harness::ce_land_due_now(&mut batch,true,tag,head,at,now).unwrap()==0 {
                break;
            }
            let attempt = batch[1];
''')
    text=text.replace('any_routed = true;', '').replace('any_reset |= did_reset;', '''
                    let ids: Vec<_> = (0..opened.len()).map(|i| (i+due_opened.len()) as u32).collect();
                    handles.resize(handles.len()+ids.len(),0);
                    assert_eq!(snapshot_abi::harness::ce_snapshot_landed(&mut batch,attempt,0,
                        routed,did_reset,&ids,&mut handles).unwrap(),0);''')
    text=text.replace('stalled_queue = Some(i);','').replace('result = verdict;', '''
                    assert_eq!(snapshot_abi::harness::ce_snapshot_landed(&mut batch,attempt,1,
                        false,false,&[],&mut handles).unwrap(),5);
                    stalled_queue = (batch[5]!=0).then_some(batch[6] as usize);
                    result = verdict;''')
    text=text.replace('self.apply_window_commit(any_routed, any_reset, due_opened);',
        '''let mut pool: Vec<_> = due_opened.into_iter().map(Some).collect();
        let opened = handles.into_iter().map(|i|pool[i as usize].take().unwrap()).collect();
        self.apply_window_commit(batch[2]!=0,batch[3]!=0,opened);''')
    f.write_text(text)

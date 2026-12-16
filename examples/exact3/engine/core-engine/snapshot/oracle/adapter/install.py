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
        body=body[:start]+Path('oracle/adapter/read_index.rs').read_text()+'\n'+body[body.index('    /// Match the exact bytecode'):]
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
    text=splice(text,'        // Map committed root slots','        let mut resources = Vec::with_capacity(authored.resources.len())',snippet('committed'))
    text=splice(text,'        // Also populate local slots','        let mut builder = Builder::new(&authored_arc',snippet('overlay'))
    text=splice(text,'    for &(name, ref val) in slot_overrides','    let mut builder = Builder::new(plan, index',snippet('overrides'))
    text+=snippet('slot_names')
    text=splice(text,'fn decode_tuple_modes' ,'impl<const DATA:',snippet('modes'))
    text=splice(text,'    fn frames(&self)',"impl Scope for DevScope",snippet('scope'))
    text=splice(text,'    fn cut(&self','/// Snapshot node id',snippet('locals'))
    text=splice(text,'        for (key, core_nodes) in core_entries','        if !live_overrides.is_empty()',snippet('pairs'))
    text=splice(text,'        if let Some(v) = self.component_arg_val(index)', '    fn resource(&mut self',snippet('derive'))
    text=text.replace('exact_core_eval::lower(plan.code(code))?.into()', 'index::lower(plan.code(code))?')
    text=splice(text,'    fn resource(&mut self' ,'    fn resource_failure(',snippet('resource_scope')+'\n')
    text=splice(text,'    fn mutation(&mut self','    fn executable(',snippet('mutation_scope')+'\n')
    text=splice(text,'            if let Some((pending, _failed, current, value, failure))','        let mut pending_mutations',snippet('live_resource'))
    text=text.replace('impl DevStyleSnapshot {',snippet('names')+'\n'+'impl DevStyleSnapshot {',1)
    for field in ['slots','derives','resources']:
        owned='s.owner.is_some()' if field!='resources' else 'false'
        root='false' if field=='resources' else 'true'
        start='self\n            .plan\n            .'+field+'\n            .iter()\n            .position('
        call=f'snapshot_name(self.plan.{field}.iter().map(|s|({owned},self.plan.str(s.name))),name,{root})'
        text=re.sub(re.escape(start)+r'[^\n]+?== name\)',lambda m:call,text)
    from . import mount
    f.write_text(mount.snapshot(text,splice,snippet))

    f=source/'builder.rs'
    text=splice(f.read_text().replace('slots_by_owner.get(&arm)','slots_by_owner.get(arm.0 as usize)'), 'let idx = if matches!(subject' ,'if let Some(arm)', '''let tag = if matches!(subject, Value::Bool(true)) { 1 } else { 2 };
                let idx = snapshot_abi::builder::ce_snapshot_arm(1,tag).unwrap() as usize;
                ''')
    text=splice(text,'                    if let Some(pos) = slot_links.iter().rposition','                        if let Some(slot_arm)',snippet('link'))
    text=splice(text,'let (idx, bound) = match subject','if let Some(arm)', '''let (tag, bound) = match subject {
                    Value::Option(Some(v)) => (3,Some((*v).clone())),
                    Value::Option(None) => (4,None),
                    _ => (6,None),
                };
                let idx = snapshot_abi::builder::ce_snapshot_arm(2,tag).unwrap();
                if idx == u32::MAX { return; }
                let idx = idx as usize;
                ''')
    text=splice(text,'        if key_code.len == 0','    fn emit_node(',snippet('key')+'\n')
    text=splice(text,'        let mut tuple = parent_tuple;', '        let prev_tuple',snippet('pins'))
    text=text.replace('for b_id in row.bindings.iter() {','for cmd in commands {\n            let b_id=ids[cmd[1] as usize];')
    text=text.replace('match b.kind {','match cmd[0] {').replace('BindingKind::Prop => match','2 => match').replace('BindingKind::Style => {','_ => {')
    text=splice(text,'                    if res.is_ok()', '        bridge::set_tuple(prev_tuple);', '''                    let effect=k::ce_snapshot_binding_result(false,true,res.is_ok(),!names.is_empty(),authored_text.is_some()).unwrap();
                    if effect>=4 { has_style=true; }
                    if effect>=5 {
                        let names_vec:Vec<String>=names.into_iter().map(|s|s.into_string()).collect();
                        let text=if effect==5 { authored_text.unwrap() } else { names_vec[0].clone() };
                        self.tokens.insert((id,style_id),(names_vec,text));
                    }
                }
            }
        }
        let effects=k::ce_snapshot_finish_patch(parent_tuple,tuple,style_patch.written.has(StyleId::TextColor),
            has_style,style_patch.mask.has(StyleId::Animation),style_patch.mask.has(StyleId::ExitAnimation)).unwrap();
        if effects&1!=0 {
            style_patch.mask.set(StyleId::TextColor);
            style_patch.written.clear(StyleId::TextColor);
        }
        if effects&2!=0 { self.journal.extend(self.keyframes.resolve(&mut style_patch.animation)); }
        if effects&4!=0 { self.journal.extend(self.keyframes.resolve(&mut style_patch.rare.exit_animation)); }
        if effects&8!=0 { self.ops.push(Op::SetStyle{id,patch:Box::new(style_patch)}); }

''')
    f.write_text(mount.builder(text,splice).replace('items.len().min(32)',
        'snapshot_abi::builder::ce_snapshot_list_cap(items.len() as u32).unwrap() as usize'))

    f=source/'harness.rs'
    text=f.read_text()
    for function,resolve,diagnostic in [
        ('dispatch_node_event','self.view.numbers.resolve(&session.reader(), node)','"unknown node {node}"'),
        ('dispatch_test_id_event','session.target(test_id)','"unknown testId `{test_id}`"')]:
        new=snippet('dispatch').replace('RESOLVE',resolve).replace('DIAGNOSTIC',diagnostic).replace('FUNCTION','ce_'+function)
        text=splice(text,'        let slot = {','\n    }',new)
    def method(text,name,new):
        i=text.index(' {\n',text.index('    pub fn '+name+'('))+3
        return text[:i]+new.rstrip()+text[text.index('\n    }',i):]
    text=method(text,'dispatch_node_event_args',snippet('args'))
    for tag,(name,payload,call) in enumerate([
            ('host_navigate_go','location','self.go(payload.take().unwrap(), &mut writes)'),
            ('host_navigate_back','()','self.back(&mut writes)'),
            ('set_committed_router','router','self.set_router_value(payload.take().unwrap(), &mut writes)')],1):
        body=snippet('navigate').replace('METHOD',str(tag)).replace('ACTION',str(tag+6)).replace('INVOKE',call)
        if tag==2:
            body=body.replace('        let mut payload=Some(PAYLOAD);\n','')
        text=method(text,name,body.replace('PAYLOAD',payload))
    text=method(text,'drain_session_commands','''        match snapshot_abi::harness::ce_drain_session_commands(self.session.is_some()).unwrap() {
            1=>self.session.as_mut().unwrap().drain_commands(), _=>vec![]
        }''')
    text=method(text,'committed_router','''        let route=self.session.as_ref().and_then(|s|s.route());
        match snapshot_abi::harness::ce_committed_router(self.session.is_some(),route.is_some()).unwrap() {
            2=>{let (routes,value)=route.unwrap(); routes.router(value)}, _=>None
        }''')
    text=method(text,'defer_due_mutation','''        match snapshot_abi::harness::ce_defer_due_mutation(self.session.is_some(),deferred).unwrap() {
            0=>false, op=>self.session.as_mut().unwrap().defer_due_mutation(index,op==3)
        }''')
    text=method(text,'queue_stall_basis','''        match snapshot_abi::harness::ce_queue_stall_basis(self.session.is_some()).unwrap() {
            5=>self.session.as_ref().unwrap().queue_stall_basis(), _=>vec![]
        }''')
    text=method(text,'resource_args_by_name','''        match snapshot_abi::harness::ce_resource_args_by_name(self.session.is_some()).unwrap() {
            6=>self.session.as_ref().unwrap().resource_asked_by_name(name), _=>None
        }''')
    text=method(text,'deliver_unlanded','''        match snapshot_abi::harness::ce_deliver_unlanded().unwrap() {
            7=>self.deliver_reply_unlanded(capability,reply), _=>unreachable!()
        }''')
    f.write_text(method(text,'land_due_now',snippet('landing')))

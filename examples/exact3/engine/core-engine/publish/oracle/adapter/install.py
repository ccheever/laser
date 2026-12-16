"""Stage the two modules and the lead's default collector in scratch."""
from pathlib import Path as P
import os, shutil, re

package=P('engine/core-engine')
modules=['publisher','publish','lib','state','submit','covered','input','host_commands','terminal_companion','dialogs','routing']

def write(path,data):
    path.parent.mkdir(exist_ok=True,parents=True)
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)

def tree_copy(rust,work):
    tree=work/'tree'
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    return tree

def bindings(abi):
    source=(abi/'publish.rs').read_text()
    def controlled(body,op,error):
        at=body.index('{')+1
        return body[:at]+f'\n        if crate::skip("{op}") {{return Err({error});}}'+body[at:]
    def observe(match):
        return controlled(match[0],match[1],'LaserError::ContractViolation')+'\n    crate::observe("'+match[1]+'");'
    observed,n=re.subn(r'(?ms)^pub fn (ce_\w+)\([^}]*?\) -> [^\n]+? \{\n.*?LaserError::from_status\(st\)\?;',observe,source)
    assert n>0 and n==source.count('pub fn ce_')
    def owner(text,prefix):
        pattern=r'(?ms)^    pub fn r#(\w+)\(.*?^        status\([^\n]+\)\?;'
        text,n=re.subn(pattern,lambda m:controlled(m[0],prefix+m[1],'Error::Refused')+'\n        crate::observe("'+prefix+m[1]+'");',text)
        assert n==text.count('pub fn r#') and n>0
        return text
    view=owner((abi/'view.rs').read_text(),'view_')
    return owner(observed,'queue_')+part('observe')+'\npub mod view {\n'+view+'\n}\n'

def install(rust,tree,abi):
    dep=tree/package/'publish-k'
    os.environ['PUBLISH_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="publish-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',bindings(abi))
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("PUBLISH_ABI"));
        println!("cargo:rustc-link-lib=static=publish");
        println!("cargo:rustc-link-lib=static=view");
        println!("cargo:rerun-if-changed={}/libview.a",env!("PUBLISH_ABI"));
        println!("cargo:rerun-if-changed={}/libpublish.a",env!("PUBLISH_ABI"));
        println!("cargo:rerun-if-env-changed=PUBLISH_ABI");
    }''')
    manifest=(rust/package/'Cargo.toml').read_text()
    write(tree/package/'Cargo.toml',manifest.replace('[dependencies]','[dependencies]\npublish-k={path="publish-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "publish-k",'+lock[at:]+'\n[[package]]\nname = "publish-k"\nversion = "0.1.0"\n')
    for name in modules:
        path=package/f'src/{name}.rs'
        text=(rust/path).read_text()
        write(tree/path,patch(name,text))

def replace(src,name,body,indent='    '):
    start=src.index('{',src.index('fn '+name+'('))+1
    end=src.index('\n'+indent+'}',start)
    return src[:start]+'\n'+body+src[end:]

def part(name):
    return P('oracle/adapter',name+'.rs').read_text()

def section(text,start,end,insert):
    a=text.index(start)
    b=text.index(end,a)
    return text[:a]+insert+'\n'+text[b:]

def patch(name,text):
    if name in ('input','lib'):
        text,n=re.subn(r'self\s*\.receiver\s*\.refused\s*\.binary_search\(&target.revision\)\s*\.(is_ok|is_err)\(\)',
            lambda m: ('!' if m[1]=='is_err' else '')+'self.receiver.refused.contains(target.revision)',text)
        assert n==1
    if name not in ('publisher','publish','lib'):
        from .loans import patch_loan
        return patch_loan(name,text)
    if name=='lib':
        text=section(text,'    let Some(rows) = held_rows else {','\n}\n',
                       part('matcher').replace('ce_bindings::','publish_k::'))
        from guard_cases import probes
        from run import rust
        original=(rust/package/'src/publish.rs').read_text()
        edges=P('oracle/guards.rs').read_text()+probes(publish(original))
        capture=P('oracle/stock.rs').read_text()
        edges+=capture[capture.index('#[test]\nfn repeated_receipt'):capture.index('#[cfg(feature="development")]')]
        return text+'''\n#[cfg(all(test,not(exact_native)))]
mod publication_guards {
    use super::*;
    use publish_k as k;
    use exact_scene::{Item, Node, Tables};
    fn item(node:u32,generation:u32,children:&[u32])->Item{
        Item{node:Node::new(node,generation,0,0,0.,0.,10.,10.),children:children.to_vec()}
    }
'''+edges+'\n}\n'
    if name=='publish':
        from .loans import publish_loans
        return publish_loans(publish(text))
    text=text.replace('use alloc::collections::BTreeMap;','').replace("/// Deltas published and not yet applied to the shown snapshot, at most.\nconst BEHIND: usize = 64;", "")
    text=section(text,'#[derive(Default)]\nstruct Behind','        #[cfg(debug_assertions)]\n        {\n            let named',part('queue'))
    change=text[text.index('pub(super) struct Change'):text.index('impl Publisher')]
    text=section(text,'pub(super) struct Publisher','    /// The revision the comparison',change+part('header'))
    text=section(text,'    /// A change against','/// The part of a revision','}')
    text=text.replace('let kept = |t: u32| t == node || t == entry;', 'let kept = |t:u32| k::ce_publish_kept(t,node,entry).unwrap();')
    text=text.replace('part.header.tables &= 1 << node | 1 << entry;', 'part.header.tables=k::ce_publish_shown(part.header.tables,node,entry).unwrap();')
    text=text.replace('if held == tables {','if same_tables(held,tables) {')
    text=section(text,'fn compare<','struct Count<',part('diff'))
    text=section(text,'fn encode(','#[cfg(test)]\nmod tests',part('encode'))
    return text

def publish(text):
    text=text.replace('use super::*;', 'use publish_k as k;\nuse super::*;',1)
    text=replace(text,'set_row_pairs','''
        self.view.loans.register(SELECT & exact_core_plan::WINDOWS!=0,config);''')
    text=replace(text,'virtualized_list_node_ids_with','''
        let selected=SELECT & exact_core_plan::WINDOWS!=0;
        let held:Vec<_>=self.session.as_ref().filter(|_|selected).into_iter()
            .flat_map(|s|s.virtualized_list_slots()).map(|slot|numbers.held(slot)
            .map_or(0,|id|u64::from(id)|(1<<32))).collect();
        let mut parents=vec![0;held.len()];
        let n=k::ce_publish_parents(selected,self.session.is_some(),&held,&mut parents).unwrap();
        assert_ne!(n,u32::MAX);
        parents.truncate(n as usize);
        parents''')
    text=replace(text,'attach_row_pairs','''
        let requested=self.view.loans.collector(held_rows.is_some());
        if k::ce_publish_attach(SELECT & exact_core_plan::WINDOWS!=0,requested.is_some(),
            rev.header.whole,!rev.removals.is_empty(),!list_parents.is_empty()).unwrap(){
            let config=requested.unwrap();
            rev.replaces=(config.collect)(held,held_rows,held_numbers,list_parents,rev);
        }''')
    text=section(text,'        if shown.session !=','        Verdict::Accepted',part('settle'))
    text=replace(text,'freeze_revision',part('freeze'))
    text=text.replace('if self.session.is_none() || self.view.status.in_flight() {',
        'if !k::ce_take_revision(self.session.is_some(),self.view.status.in_flight()).unwrap() {')
    text=text.replace('let based = allowed && self.view.scene.based() && self.view.last.is_some();',
        'let based=k::ce_publish_delta(false,allowed,self.view.scene.based(),self.view.last.is_some()).unwrap();')
    text=text.replace('let based = allowed && self.view.last.is_some();',
        'let based=k::ce_publish_delta(true,allowed,false,self.view.last.is_some()).unwrap();')
    text=section(text,'        let direct = based','        if direct && !structural', '''
        let direct=k::ce_publish_walk(based,self.view.scene.based(),self.view.sites.navigation,
            self.receiver.needs_text_comparison(),self.view.last.as_ref().is_none_or(|l|l.nav.is_some())).unwrap();''')
    text=text.replace('if direct && !structural {',
        'if k::ce_publish_stage(true,change.is_some(),self.view.last.is_some(),structural,stacking.is_some(),direct,false).unwrap()==1 {')
    text=text.replace('let updates = change.filter(|_| !structural).map(|c| c.updated);',
        '''let stage=k::ce_publish_stage(false,change.is_some(),self.view.last.is_some(),structural,false,false,false).unwrap();
        let updates=change.filter(|_|stage==1).map(|c|c.updated);''')
    text=text.replace('if structural => {','if k::ce_publish_stage(cfg!(exact_native),true,true,structural,true,false,false).unwrap()==2 => {')
    text=text.replace('if !structural && self.view.sites.keeps_stacking(core, last, &change.updated) =>',
        'if k::ce_publish_stage(true,true,true,structural,false,false,!structural && self.view.sites.keeps_stacking(core,last,&change.updated)).unwrap()==3 =>')
    start='            let next_covered: alloc::collections::BTreeSet'
    # The lead's compose.stores consumes this intermediate text and
    # installs the aggregate's own shared prefix for its input adapter.
    if os.environ.get('CE_ABI'):
        text=section(text,start,'                self.view.covered_headers = next_covered;',part('aggregate_covered'))
    else:
        text=section(text,start,'                if let Some(session) = &mut self.session {',part('covered'))
    text=section(text,'                        if direct\n','                        {\n                            #[cfg(not(target_os = "android"))]',"""
                        if k::ce_publish_direct(direct,self.view.sites.dialogs,
                            direct && self.view.sites.dialogs && built.stage_menus(last,self.view.scene.snapshot())).unwrap()""")
    text=section(text,'        if self.view.last.is_none()\n','            let restored =',"""
        if k::ce_publish_base(self.view.last.is_some(),self.view.scene.based(),
            self.view.scene.acknowledged_tables().is_some()).unwrap()==1 {""")
    text=text.replace('None if self.has_resolved_dialog_commands()', 'None if k::ce_publish_effect(false,self.has_resolved_dialog_commands()).unwrap()')
    text=section(text,'            c.bytes_copied += 2 * bytes;', '        });',part('work'))
    text=section(text,'            c.entries_compared += entries + held.map_or', '        });',"""
            let mut counts=[0;3];
            let fits=k::ce_publish_work(false,self.view.scene.based(),false,held.is_some(),entries,0,0,
                held.map_or(0,|t|publication::extent(t).0),&mut counts).unwrap();
            c.entries_compared+=if fits {counts[0]} else {entries+counts[0]};
            c.whole_projections+=counts[2];""")
    text=section(text,'                    if rev.header.whole == 0 && !rev.removals.is_empty() {\n                        // Only the projection',
                 '\n                }\n            }\n        }',part('pair_source'))
    text=text.replace('if rev.header.whole == 0 && !rev.removals.is_empty() {',
                      'if k::ce_publish_pair_source(true,true,true,rev.header.whole,!rev.removals.is_empty(),false,true).unwrap()==1 {')
    text=text.replace('if rev.header.whole == 0\n                                                && !rev.removals.is_empty()\n                                                && !list_parents.is_empty()',
        'if k::ce_publish_attach(true,true,rev.header.whole,!rev.removals.is_empty(),!list_parents.is_empty()).unwrap()')
    return text

"""Stage just the two implementation files over the pinned workspace."""
from pathlib import Path as P
import os, shutil

package=P('engine/core-engine')

def write(path,data):
    path.parent.mkdir(exist_ok=True,parents=True)
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)

def tree_copy(rust,work):
    tree=work/'tree'
    if not tree.is_dir():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    return tree

def install(rust,tree,abi):
    dep=tree/package/'publish-k'
    os.environ['PUBLISH_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="publish-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'publish.rs').read_text())
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("PUBLISH_ABI"));
        println!("cargo:rustc-link-lib=static=publish");
        println!("cargo:rerun-if-changed={}/libpublish.a",env!("PUBLISH_ABI"));
        println!("cargo:rerun-if-env-changed=PUBLISH_ABI");
    }''')
    manifest=(rust/package/'Cargo.toml').read_text()
    write(tree/package/'Cargo.toml',manifest.replace('[dependencies]','[dependencies]\npublish-k={path="publish-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "publish-k",'+lock[at:]+'\n[[package]]\nname = "publish-k"\nversion = "0.1.0"\n')
    for name in ['publisher','publish']:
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
    if name=='publish':
        return publish(text)
    text=section(text,'#[derive(Default)]\nstruct Folded','impl Folded',part('fold'))
    for old,new in [('self.nodes.insert(x.key as u32,','self.nodes.add(x.key,'),
                    ('self.nodes.insert(n.node,','self.nodes.add(n.key(),'),
                    ('self.entries.insert(','self.entries.add(')]:
        assert old in text
        text=text.replace(old,new)
    text=section(text,'        let mut removals = Vec::new();','        let header = Header',part('fold_emit'))
    text=text.replace('            items,\n            rows,','            items:items.iter().collect(),\n            rows,',1)
    change=text[text.index('pub(super) struct Change'):text.index('impl Publisher')]
    text=section(text,'pub(super) struct Publisher','    /// The revision the comparison',change+part('header'))
    text=section(text,'    /// A change against','/// The part of a revision','}')
    text=text.replace('let kept = |t: u32| t == node || t == entry;', 'let kept = |t:u32| k::ce_publish_kept(t,node,entry).unwrap();')
    text=text.replace('part.header.tables &= 1 << node | 1 << entry;', 'part.header.tables=k::ce_publish_shown(part.header.tables,node,entry).unwrap();')
    text=section(text,'fn compare<','struct Count<',part('diff'))
    text=section(text,'fn encode(','#[cfg(test)]\nmod tests',part('encode'))
    return text

def publish(text):
    text=text.replace('use super::*;', 'use publish_k as k;\nuse super::*;',1)
    text=replace(text,'set_row_pairs','''
        let grant=k::ce_set_row_pairs(SELECT & exact_core_plan::WINDOWS!=0,1,2).unwrap();
        if grant==2 { self.view.row_pairs=config; }''')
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
        if k::ce_publish_attach(SELECT & exact_core_plan::WINDOWS!=0,self.view.row_pairs.is_some(),
            rev.header.whole,!rev.removals.is_empty(),!list_parents.is_empty()).unwrap(){
            let config=self.view.row_pairs.unwrap();
            rev.replaces=(config.collect)(held,held_rows,held_numbers,list_parents,rev);
        }''')
    text=section(text,'        if shown.session !=','        // The revision builder',part('settle'))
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
    return text

import os,re,sys
from pathlib import Path as P
from harvest import write,reset,pkg

def replace(src,name,body,index=0):
    m=list(re.finditer(r'(?m)^([ \t]*)(?:pub(?:\([^)]*\))? )?fn '+name+r'[(<]',src))[index]
    a=src.index('{',m.end())+1
    b=src.index('\n'+m[1]+'}',a)
    return src[:a]+'\n'+body+src[b:]

def section(src,a,b,body):
    i=src.index(a)
    return src[:i]+body+'\n'+src[src.index(b,i):]

def part(name):
    return P('oracle/adapter',name+'.rs').read_text()

def covered(src):
    src=src.replace('use super::*;', 'use super::*;\nuse routes_k as k;')
    src=replace(src,'number','k::ce_routes_number(id.slot,id.generation).unwrap()')
    src=replace(src,'clear','self.0.set(Vec::with_capacity(k::ce_routes_clear().unwrap() as usize));')
    src=src.replace('held.truncate(2);','held.truncate(k::ce_routes_forget(held.len() as _).unwrap() as usize);')
    src=src.replace('held.len() > 2','k::ce_routes_is_held(held.len() as _).unwrap()')
    src=replace(src,'seat','''
        let mut held=self.0.take();
        let fresh=if held.is_empty(){read()}else{0..0};
        let pair=k::ce_routes_seat(&held,fresh.start,fresh.end).unwrap();
        let seat=(pair>>32) as u32..pair as u32;
        if held.is_empty(){held.extend([seat.start as u64,seat.end as u64]);}
        self.0.set(held);
        seat''')
    src=replace(src,'hold','''
        let mut held=self.0.take();
        let input:Vec<_>=nodes.iter().copied().map(number).collect();
        held.resize(3+moved.len()+input.len(),0);
        assert!(k::ce_routes_hold(moved,&input,&mut held).unwrap());
        self.0.set(held);''')
    src=replace(src,'read','''
        let held=self.0.take();
        let offset=k::ce_routes_read(&held,moved).unwrap();
        let found=(offset!=0).then(||read(&held[offset as usize..]));
        self.0.set(held);
        found''')
    src=replace(src,'covered','''
    let rows: Vec<_>=entries.flat_map(|(e,_)|[e.node,e.outlet,e.order,e.modal_group,e.column]).collect();
    let n=rows.len()/5;
    let mut dst=vec![0;n];
    let s=selected.cloned().unwrap_or_default();
    let size=k::ce_routes_covered(&rows,selected.is_some(),s.start,s.end,&mut vec![0;n],&mut vec![0;n],&mut dst).unwrap();
    assert!(size as usize<=n);
    dst.truncate(size as usize);
    dst''')
    src=replace(src,'navigates','''
        #[cfg(exact_native)]
        let bar=(SELECT & exact_core_plan::NATIVE_BAR != 0,self.view.sites.navigation);
        #[cfg(not(exact_native))]
        let bar=(false,false);
        k::ce_routes_navigates(bar.0,bar.1,ROUTES,self.plan.router.is_some()).unwrap()''')
    src=src.replace('if !self.navigates() {','if k::ce_routes_judge(self.navigates(),false,false,false,0).unwrap()==0 {')
    src=src.replace('let moved = match self.view.status.dirty() {','let moved = match k::ce_routes_judge(true,self.view.status.dirty(),false,false,0).unwrap()==3 {')
    src=src.replace('if !self.view.status.routed() && moved.is_empty() {','if k::ce_routes_judge(true,false,self.view.status.routed(),true,moved.len() as _).unwrap()==1 {')
    src=src.replace('nodes.binary_search(&number(at)).is_ok()','k::ce_routes_contains(nodes,number(at)).unwrap()')
    src=src.replace('if let Some(last) = &self.view.last {','if let Some(last) = &self.view.last {')
    src=src.replace('let target = if scene.parent(node).is_some() {','let mounted=scene.parent(node).is_some(); let target = if mounted {')
    src=src.replace('        #[cfg(not(exact_native))]\n        if let Some(last)', '        let target=k::ce_routes_published(mounted,self.session.is_some(),node,target).unwrap();\n        #[cfg(not(exact_native))]\n        if let Some(last)')
    src=section(src,'            let Some(held) = held.filter','        };\n        core::iter::successors','''
            let over=held.and_then(|h|selected.over(h.order));
            match k::ce_routes_entry_coverage(node,held.map_or(0,|h|h.node),held.is_some(),over.is_some()).unwrap(){
                0=>false,1=>true,_=>{
                    let original=held.unwrap().outlet;
                    let mut outlet=original;
                    over.unwrap().any(|visit|{
                        let row=entry(visit).unwrap_or_default();
                        let result=k::ce_routes_over(original,outlet,row.node,row.outlet).unwrap();
                        outlet=result as u32;
                        result>>32!=0
                    })
                }
            }''')
    src=replace(src,'moved',part('movement'))
    src=src.replace('nodes.filter(|node| scene.inert(*node))','nodes.filter(|node| k::ce_routes_live_node(*node,scene.inert(*node)).unwrap())')
    return src

def install(rust,tree,abi,modules):
    reset(rust,tree)
    root=tree/pkg
    dep=root/'routes-k'
    os.environ['CE_ROUTES_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="routes-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[dependencies]\nserde="1"\nserde_json="1"\n')
    write(dep/'lib.rs',(abi/'routes.rs').read_text()+'\npub use {serde,serde_json};\npub mod route {\n'+(abi/'route.rs').read_text()+'\n}\npub mod location {\n'+(abi/'location.rs').read_text()+'\n}\n')
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("CE_ROUTES_ABI"));
        println!("cargo:rustc-link-lib=static=routes");
        println!("cargo:rustc-link-lib=static=provider");
        println!("cargo:rustc-link-lib=static=location");
        println!("cargo:rerun-if-changed={}/liblocation.a",env!("CE_ROUTES_ABI"));
        println!("cargo:rerun-if-changed={}/libprovider.a",env!("CE_ROUTES_ABI"));
        println!("cargo:rerun-if-changed={}/libroutes.a",env!("CE_ROUTES_ABI"));
    }''')
    write(root/'Cargo.toml',(rust/pkg/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\nroutes-k={path="routes-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    i=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:i]+'\n "routes-k",'+lock[i:]+'\n[[package]]\nname = "routes-k"\nversion = "0.1.0"\ndependencies = ["serde","serde_json"]\n')
    for name in modules:
        path=pkg/'src'/(name+'.rs')
        write(tree/path,globals()[name]((rust/path).read_text()))

def dependency():
    lib=part('route/lib')
    project=part('route/project')
    tags=project[project.index('pub(super) fn tags'):project.index('pub fn compute_column_rects')]
    steps=lib[lib.index('macro_rules! verb'):lib.index('pub fn validate_restored')]
    return ('mod wire {\n'+part('transport')+steps.replace('project::tags','tags')+
            tags+project[project.index('pub fn project_stacks_for_viewport'):]+ '\n}\n')

def routing(src):
    from .routing import patch
    return canonical_module()+patch(src).replace('exact_core_route::canonical_url','canonical::canonical_url')

def dialogs(src):
    return part('dialog')

def canonical_module():
    import json,providers
    src=P('vendor/core-route/oracle/adapter')
    adapter=(src/'lib.rs').read_text()
    literals=sorted(set(re.findall(r'b"([^"\\]*)"',providers.canonical())))
    return ('mod canonical {\nuse routes_k::location as k;\nuse exact_location::{Reason,Refusal};\n'
            'use exact_plan::Plan;\nuse wire::Wire;\nmod fixes {pub const LITERALS: &[&str]=&'+
            json.dumps(literals,ensure_ascii=False)+';}\nmod wire {\n'+(src/'wire.rs').read_text()+
            '\n}\n'+adapter[adapter.index('fn bytes('):adapter.index('pub fn check_open_patterns(')]+'\n}\n')

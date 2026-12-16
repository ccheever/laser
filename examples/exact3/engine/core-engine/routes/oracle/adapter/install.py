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
    # Preserve the pin's selector and set for the independent cfg(test) projection.
    a=src.index("fn covered<'a>")
    selector=src[a:src.index('\n}',a)+2].replace("fn covered<","fn reference_covered<")
    a=src.index('    fn live_coverage(')
    reference=src[a:src.index('\n    }',a)+6].replace('fn live_coverage','fn reference_coverage')
    reference=reference.replace('let nodes = covered(', 'let nodes = reference_covered(')
    reference=reference.replace('BTreeSet<','alloc::collections::BTreeSet<')
    src=src.replace('use super::*;', 'use super::*;\nuse routes_k as k;')
    src=section(src,'const KEYED:', 'fn number(', '')
    src=replace(src,'number','k::ce_routes_number(id.slot,id.generation).unwrap()')
    src=src.replace('use alloc::collections::BTreeSet;','')
    src=section(src,'#[derive(Default)]','/// The nodes of the entries',part('held'))
    src=src.replace('self.view.covered.seat(|| routing::seat(session))','''match self.view.covered.interval(None) {
            Some(seat)=>seat,
            None=>self.view.covered.interval(Some(routing::seat(session))).unwrap()
        }''')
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
    src=section(src,'        let covers = |nodes:', '\n    }', '''
        let mut path=Vec::new();
        session.reader().ancestor(id,|at|{path.push(number(at));false});
        let cache=&self.view.covered;
        match cache.query(&path,&moved,None) {
            Some(answer)=>answer,
            None=>cache.query(&path,&moved,Some(self.live_coverage())).unwrap()
        }''')
    src=src.replace('self.live_coverage().expect(', 'self.reference_coverage().expect(')
    src=src.replace('Option<BTreeSet<SlotId>>','Option<Vec<u64>>')
    src=src.replace('Some(nodes.into_iter().filter_map(resolve).collect())','''
        let mut live:Vec<_>=nodes.into_iter().filter_map(resolve).map(number).collect();
        let n=k::ce_routes_mounts(&mut live).unwrap();
        live.truncate(n as usize);
        Some(live)''')
    a=src.index('        let target = if scene.parent')
    b=src.index('        #[cfg(not(exact_native))]',a)
    src=src[:a]+'''
        let mut path=Vec::new();
        let mounted=scene.parent(node).is_some();
        if !mounted {
            if let Some(session)=self.session.as_ref(){
                session.reader().ancestor(id,|at|{
                    if let Some(n)=self.view.numbers.held(at){
                        path.extend([n,scene.parent(n).is_some() as u32]);
                    }
                    false
                });
            }
        }
        let target=k::ce_routes_target(node,mounted,self.session.is_some(),&path).unwrap();
''' +src[b:]
    src=src.replace('if !tabs {','if k::ce_routes_tabs(tabs,false,false).unwrap()==0 {')
    src=src.replace('let Some(selected) = selected else {','if k::ce_routes_tabs(tabs,true,selected.is_some()).unwrap()==0 {')
    src=src.replace('let entry = |visit: u64| {','let selected=selected.unwrap(); let entry = |visit: u64| {')
    src=section(src,'        let covered = |node: u32|', '\n    }',part('scan'))
    src=replace(src,'moved',part('movement'))
    src=src.replace('nodes.filter(|node| scene.inert(*node))','nodes.filter(|node| k::ce_routes_live_node(*node,scene.inert(*node)).unwrap())')
    src=src.replace('    fn live_coverage(', '    #[cfg(test)]\n'+reference+'\n    fn live_coverage(')
    return src+'\n#[cfg(all(test,not(exact_native)))]\n'+selector+'\n'

def install(rust,tree,abi,modules):
    reset(rust,tree)
    root=tree/pkg
    dep=root/'routes-k'
    os.environ['CE_ROUTES_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="routes-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'routes.rs').read_text()+'\n\npub mod route {\n'+(abi/'route.rs').read_text()+'\n}\npub mod location {\n'+(abi/'location.rs').read_text()+'\n}\n')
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
    write(tree/'Cargo.lock',lock[:i]+'\n "routes-k",'+lock[i:]+'\n[[package]]\nname = "routes-k"\nversion = "0.1.0"\n')
    for name in modules:
        path=pkg/'src'/(name+'.rs')
        write(tree/path,globals()[name]((rust/path).read_text()))

    if 'routing' in modules:
        route_consumers(root/'src')

def route_consumers(src):
    # Rewire scratch consumer signatures only. Scene storage is still
    # exact_scene::Rows, created once at the original clone sites.
    for name in ['publication','publication/structure','native','publish']:
        path=src/(name+'.rs')
        code=path.read_text()
        code=code.replace('tables.sides.entries.clone_from(&entries.rows);',
                          'tables.sides.entries = entries.rows.scene_rows();')
        code=code.replace('entries: &Rows<Entry>,', 'entries: &crate::routing::VisitRows,')
        code=code.replace('entries: entries.clone(),', 'entries: entries.scene_rows(),')
        code=code.replace('pushed: &BTreeSet<u64>,', 'pushed: &crate::routing::VisitRows,')
        code=code.replace('entries.pushed', 'entries.rows')
        code=code.replace('pushed.iter().copied()', 'pushed.pushed_ids()')
        write(path,code)

    state=src/'state.rs'
    code=state.read_text().replace('for (id,(e,_)) in &self.entries.rows {',
        'for (id,(e,_)) in self.entries.rows.iter() {')
    if code!=state.read_text(): write(state,code)

def dependency():
    return 'mod wire {\n'+part('transport')+'\n}\n'

def routing(src):
    from .routing import patch
    return part('sizes')+canonical_module()+patch(src).replace('exact_core_route::canonical_url','canonical::canonical_url')

def dialogs(src):
    return part('names')+part('top')+part('dialog')

def canonical_module():
    import json,providers
    src=P('vendor/core-route/oracle/adapter')
    adapter=(src/'lib.rs').read_text()
    # Bound the hints, then let the provider request the last partial doubling.
    adapter=adapter.replace('plan.0.len() + 4096 + raw.len() * 16',
        'super::route_capacity(plan.0.len().saturating_add(4096).saturating_add(raw.len().saturating_mul(16)))')
    adapter=adapter.replace('wire::width(a.len() * 2).map_err(limit)?;',
        'let next=super::route_grow(a.len()).ok_or_else(||limit(wire::LIMIT))?;')
    adapter=adapter.replace('a.resize(a.len() * 2, 0);','a.resize(next, 0);')
    assert 'a.resize(next, 0);' in adapter
    literals=sorted(set(re.findall(r'b"([^"\\]*)"',providers.canonical())))
    return ('mod canonical {\nuse routes_k::location as k;\nuse exact_location::{Reason,Refusal};\n'
            'use exact_plan::Plan;\nuse wire::Wire;\nmod fixes {pub const LITERALS: &[&str]=&'+
            json.dumps(literals,ensure_ascii=False)+';}\nmod wire {\n'+(src/'wire.rs').read_text()+
            '\n}\n'+adapter[adapter.index('fn bytes('):adapter.index('pub fn check_open_patterns(')]+'\n}\n')

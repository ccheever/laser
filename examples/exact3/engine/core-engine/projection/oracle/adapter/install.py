"""Replace bodies in the disposable workspace. Rust owns typed reader access."""
from pathlib import Path as P
import shutil

def link(tree,abi):
    package=tree/'engine/core-engine'
    dep=package/'ce-projection-abi'
    dep.mkdir(exist_ok=True)
    (dep/'Cargo.toml').write_text('''[package]
name="ce-bindings"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
''')
    shutil.copy(abi/'projection.rs',dep/'lib.rs')
    shutil.copy(abi/'libprojection.a',dep)
    shutil.copy(abi/'ledger.rs',dep)
    shutil.copy(abi/'libledger.a',dep)
    with (dep/'lib.rs').open('a') as f: f.write('\npub mod ledger;\n')
    (dep/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=projection");
    println!("cargo:rustc-link-lib=static=ledger");
    println!("cargo:rerun-if-changed=libledger.a");
    println!("cargo:rerun-if-changed=libprojection.a");
}
''')
    manifest=package/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nce-bindings = { path = "ce-projection-abi" }'))
    lock=tree/'Cargo.lock'
    text=lock.read_text()
    at=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
    lock.write_text(text[:at]+'\n "ce-bindings",'+text[at:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')

def body(text,fn,code,indent=4):
    left=text.index('{',text.index('fn '+fn+'('))
    right=text.index('\n'+' '*indent+'}',left)
    return text[:left+1]+'\n'+code+text[right:]

def replace(text,start,end,code):
    a=text.index(start)
    b=text.index(end,a)
    return text[:a]+code+text[b:]

def read(name):
    return (P(__file__).parent/(name+'.rs')).read_text()

def images(src):
    from .gallery import gallery
    state=src/'state.rs'
    state.write_text(state.read_text().replace('image_intrinsics: alloc::collections::BTreeMap<u32, (u32, (f32, f32))>',
                                               'image_intrinsics: crate::image_sizes::Intrinsics'))
    path=src/'image_sizes.rs'
    text=path.read_text()
    text=body(text,'apply_image_sizes',read('apply'))
    text=text.replace('    fn apply_image_sizes(',read('loans').replace('Some(&(g,','Some((g,')+'    fn apply_image_sizes(')
    text=body(text,'image_sizes_raw',read('raw'))
    text=body(text,'retire_image_sizes',read('retire'))
    text=body(text,'webview_target','''
        if self.view.scene.session()!=session {return None;}
        let slot=self.displayed(target,|scene,t|ce_bindings::ce_webview_policy(
            t.revision,scene.header.revision,t.generation.into(),
            scene.item(t.node).map_or(u64::MAX,|item| item.node.generation.into())).unwrap())?;
        let (_,site)=self.view.sites.site(self.session.as_ref()?.core(),slot)?;
        let grant=ce_bindings::ce_webview_grant(session,self.view.scene.session(),site.node_type==NodeType::WebView as u8,site.declaration).unwrap();
        (grant!=0).then_some((slot,grant as u32))
''')
    text=text.replace('current.try_string().ok().as_deref() != Some(source)',
                      '!current.try_string().ok().is_some_and(|s|ce_bindings::ce_webview_size_for_source(source.as_bytes(),s.as_bytes()).unwrap())')
    text=replace(text,'        if current != resource','        let Some(session) = self.session.as_mut()', '''
        let frame=self.view.scene.snapshot().item(target.node).map_or(u64::MAX,|item|item.node.width.to_bits().into());
        if !ce_bindings::ce_webview_size(resource,current,width.to_bits(),height.to_bits(),frame).unwrap(){return false;}
''')
    text=replace(text,'        Some(if const { SELECT & exact_core_plan::WINDOWS','\n    }','''
        let listed=if SELECT & exact_core_plan::WINDOWS!=0 {style_reader.list_generation(id)} else {None};
        Some(ce_bindings::ce_node_generation(row.mount_generation.into(),listed.map_or(u64::MAX,u64::from)).unwrap() as u32)''')
    text=body(text,'image_scroll_visible','''
        let id=self.session.as_ref().and_then(|s|s.shown_target(&self.view.numbers,node,generation));
        ce_bindings::ce_image_scroll_visible(id.is_some(),id.is_some_and(|id|self.covers(id,node))).unwrap()''')
    text=replace(text,'        let verdict = if !resolved','        self.record(','''
        let verdict=if ce_bindings::ce_image_scroll(resolved,&value,record.value_offset,record.value_count).unwrap(){
            let start=record.value_offset as usize;
            let s=std::str::from_utf8(&value[start..start+record.value_count as usize]).unwrap();
            self.report_scroll(record,s,&mut writes)
        } else { Verdict::Dropped };
''')
    path.write_text(gallery(text)+'\n'+read('intrinsics'))

def publication(src):
    from .walker import walker
    from .publication import adapt
    path=src/'publication.rs'
    text=path.read_text()
    text=replace(text,'        let rtl = matches!(kind,','        #[cfg(exact_native)]\n        let (flags, preview)',
                 read('flags')+'        let flags=ce_bindings::ce_projection_flags(&facts).unwrap();\n')
    text=walker(adapt(text)).replace('&entries.pushed','entries')
    path.write_text(body(text,'install',read('staged'))+'\n'+read('epoch'))

def structure(src):
    from .structure import adapt
    path=src/'publication/structure.rs'
    text=path.read_text().split('fn heaviest_increasing(')[0].rstrip()
    # Its only production caller now passes its untrimmed lists to K.
    while text.splitlines()[-1].lstrip().startswith(('///','#[','//')):
        text=text.rsplit('\n',1)[0].rstrip()
    path.write_text(adapt(text).replace('pushed: &BTreeSet<u64>', 'pushed: &crate::routing::Entries'))

def install(src):
    from .loans import visits,epoch,integrated_owners
    visits(src)
    epoch(src)
    images(src)
    publication(src)
    structure(src)
    integrated_owners(src)

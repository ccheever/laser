from pathlib import Path as P
import os
from workspace import package,write

def replace(source,name,body,indent='    '):
    a=source.index('{',source.index('fn '+name+'('))+1
    b=source.index('\n'+indent+'}',a)
    return source[:a]+'\n'+body+source[b:]

def section(code,start,end,insert):
    a=code.index(start)
    b=code.index(end,a)
    return code[:a]+insert+'\n'+code[b:]

def part(name):
    return P('oracle/adapter',name+'.rs').read_text()

def patch(code):
    code='use viewport_k as k;\nfn verdict(code:u32)->Verdict {Verdict::ALL[code as usize]}\nmod transport {\n'+part('transport')+'\n}\n'+code
    code=section(code,'    pub fn update_controller_regions(', '    pub fn keyboard_policy(',part('owner'))
    code=section(code,'    #[cfg(not(exact_core_no_std))]\n    pub(super) fn resize_recorded_viewport', '    /// LLP 1263.002',part('resize'))
    code=replace(code,'resize_with_insets','self.viewport_call(3,ViewportSample{safe_area:insets,..ViewportSample::from_viewport(viewport)},0.,None).0')
    code=replace(code,'viewport_sample','let mut dst=[0;55]; assert!(k::ce_viewport_sample(&self.viewport_row(),&mut dst).unwrap()); transport::unpack(&dst)')
    code=replace(code,'sample','''
    let mut dst=[0;3];
    match k::ce_sample(v.width.to_bits(),v.height.to_bits(),v.font.to_bits(),&mut dst).unwrap(){
        0=>Ok(Some((Constraints::new(dst[0] as _,dst[1] as _),BodyFont::from_points(f32::from_bits(dst[2])).unwrap()))),
        1=>Ok(None),2=>Err(LayoutRefusalKey::FontRange),_=>unreachable!()
    }''','')
    code=section(code,'    /// LLP 1263.002','    /// Return the current committed [', '')
    code=section(code,'    pub fn keyboard_policy(', '    fn viewport_row(',part('scroll'))
    code=code[:code.index('    use super::publication::side;',code.index('pub(super) fn publish_overflow'))]+part('overflow')+'}\n'
    code=code.replace("if node == 0 {","if !k::ce_navigation_scroll_clearances(true,node).unwrap() {")
    code=code.replace("return row.cover != 0;", "return k::ce_viewport_cover(snapshot.header.revision,true,row.cover!=0).unwrap()==1;")
    code=code.replace("row.cover != 0);","k::ce_viewport_cover(snapshot.header.revision,true,row.cover!=0).unwrap()==1);")
    code=code.replace("any(|b| exact_core_plan::native_tables::literal_viewport_cover(&self.plan, &b))","any(|b|k::ce_viewport_cover(0,true,exact_core_plan::native_tables::literal_viewport_cover(&self.plan,&b)).unwrap()==1)")
    code=section(code,'/// The run style of a measured text','#[cfg(exact_core_no_std)]\npub(super) fn measure_points',part('measure'))
    code=section(code,'#[cfg(exact_core_no_std)]\npub(super) fn measure_points','/// The room a turn list',part('nostd'))
    for src,dst in [('to_core_env','unpack_env'),('from_core_env','pack_env'),('from_core_fold','pack_fold')]:
        code=code.replace('pub(super) fn '+src+'(', 'fn '+dst+'(')
    code+=part('env')
    code=code.replace('std::array::from_fn','core::array::from_fn')
    from . import host
    return host.patch(code,replace,section)

def install(rust,tree,abi):
    pkg=tree/package
    dep=pkg/'viewport-k'
    os.environ['VIEWPORT_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="viewport-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'viewport.rs').read_text())
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("VIEWPORT_ABI"));
        println!("cargo:rustc-link-lib=static=viewport");
        println!("cargo:rerun-if-changed={}/libviewport.a",env!("VIEWPORT_ABI"));
    }''')
    write(pkg/'Cargo.toml',(rust/package/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\nviewport-k={path="viewport-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "viewport-k",'+lock[at:]+'\n[[package]]\nname = "viewport-k"\nversion = "0.1.0"\n')
    write(pkg/'src/viewport.rs',patch((rust/package/'src/viewport.rs').read_text()))

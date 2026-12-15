#[path="bridge.rs"]
pub(super) mod k;
#[path="world_audit.rs"]
mod world_audit;
use super::*;
use std::{collections::BTreeMap,process::Command};
use world_audit::WorldRendererPolicy;

const TABLE_PACKAGE:&str="exact-apple-world-table";
fn header()->&'static str{
    static HEADER:std::sync::LazyLock<String>=std::sync::LazyLock::new(||k::as_text(k::bytes(|d|k::at_world_header(0,d)).unwrap()));
    &HEADER
}
pub(super) fn contact_surfaces(manifest:&serde_json::Value,worlds:&BTreeMap<String,String>)->Result<Vec<String>>{
    let s=serde_json::to_vec(manifest).map_err(|e|e.to_string())?;
    contacts(&s,worlds)
}
fn contacts(s:&[u8],worlds:&BTreeMap<String,String>)->Result<Vec<String>>{
    let keys=k::frame(worlds.keys());
    Ok(k::strings(&k::tape(s.len(),|e,t,d|k::at_world_contacts(s,&keys,e,t,d))?))
}
pub(super) fn attach(root:&Path,worlds:&BTreeMap<String,String>,captured:bool,two:bool,bridge:&mut String,sources:&mut Vec<PathBuf>){
    let data=k::bytes(|d|k::at_world_attach(!worlds.is_empty(),captured,two,d)).unwrap();
    let mut parts=k::strings(&data).into_iter();
    if let Some(text)=parts.next(){bridge.push_str(&text);}
    sources.extend(parts.map(|s|root.join(s)));
}
pub(super) fn link_if_selected(root:&Path,app:&Path,worlds:&BTreeMap<String,String>,sim:bool,out:&Path,args:&mut Vec<String>)->Result<()>{
    let data=k::bytes(|d|k::at_world_link(!worlds.is_empty(),sim,d))?;
    let mut items=k::strings(&data).into_iter();
    if let Some(target)=items.next(){
        args.push(build_archive(root,app,worlds,&target,out)?.display().to_string());
        args.extend(items);
    }
    Ok(())
}
fn hooks(out:&mut String,view:bool,canvas:bool,worlds:bool,surface:Option<&str>,contacts:&[String]){
    let list=k::frame(contacts);
    let text=k::bytes(|d|k::at_world_hooks(view,canvas,worlds,surface.is_some(),surface.unwrap_or_default().as_bytes(),&list,d)).unwrap();
    out.push_str(&k::as_text(text))
}
pub(super) fn emit_view_hooks(out:&mut String,s:&super::swift_hooks::SwiftHooks){
    hooks(out,true,s.canvas,s.worlds,s.world_surface.as_deref(),&s.contact_surfaces)
}
pub(super) fn emit_swift_hooks(out:&mut String,worlds:bool,surface:Option<&str>,contacts:&[String]){
    hooks(out,false,false,worlds,surface,contacts)
}
type Map=BTreeMap<String,String>;
fn table_source(w:&Map)->Result<String>{table_source_with_shaders(w,&Map::new(),&Map::new())}
fn table_source_with_shaders(w:&Map,shaders:&Map,assets:&Map)->Result<String>{
    let optional=|v:Option<&String>|{
        let mut data=vec![v.is_some() as u8];
        if let Some(s)=v {data.extend(s.as_bytes());}
        data
    };
    let fields=w.iter().flat_map(|(name,pkg)|[name.as_bytes().to_vec(),pkg.as_bytes().to_vec(),optional(shaders.get(name)),optional(assets.get(name))]);
    let data=k::frame(fields);
    Ok(k::as_text(k::bytes(|d|k::at_world_source(&data,d))?))
}
#[cfg(test)]
fn table_crate(root:&Path,app:&Path,w:&Map,out:&Path)->Result<PathBuf>{
    table_crate_with_dirs(root,app,w,out).map(|(p,_)|p)
}
fn table_crate_with_dirs(root:&Path,app:&Path,w:&Map,out:&Path)->Result<(PathBuf,BTreeMap<String,PathBuf>)>{
    let path=app.join("Cargo.toml");
    let doc=if path.is_file(){fs::read_to_string(&path).map_err(|e|format!("cannot read {}: {e}",path.display()))?}else{String::new()};
    let game=root.join("game");
    let ws=fs::read_to_string(game.join("Cargo.toml")).unwrap_or_default();
    let mut dirs=BTreeMap::new();
    let mut fields=vec![];
    for (surface,pkg) in w {
        let resolve=|s:&str,base:&Path,stage|k::tape(s.len(),|e,t,d|k::at_world_resolve(s.as_bytes(),&k::display(app),&k::display(base),surface.as_bytes(),pkg.as_bytes(),stage,e,t,d));
        let mut reply=resolve(&doc,app,0)?;
        if reply[0]==1{reply=resolve(&ws,&game,1)?;}
        if reply[0]==2 {
            let members=k::strings(&reply[1..]);
            for member in members {
                let candidate=Path::new(&member);
                reply=match fs::read_to_string(candidate.join("Cargo.toml")){
                    Ok(text)=>resolve(&text,candidate,2)?,
                    Err(_)=>resolve("",candidate,3)?,
                };
                if reply[0]!=3 {break;}
            }
            if reply[0]!=0{reply=resolve("",&game,3)?;}
        }
        assert_eq!(reply[0],0);
        let dir=PathBuf::from(str::from_utf8(&reply[1..]).unwrap());
        fields.extend([pkg.as_bytes().to_vec(),k::display(&dir)]);
        dirs.insert(surface.clone(),dir);
    }
    let names=k::frame(fields);
    let text=k::tape(doc.len(),|e,t,d|k::at_world_table(doc.as_bytes(),&k::display(app),&k::display(&root.join("apple/world")),&names,e,t,d))?;
    let dir=out.join("world-table");
    fs::create_dir_all(&dir).map_err(|e|format!("cannot make {}: {e}",dir.display()))?;
    fs::write(dir.join("Cargo.toml"),text).map_err(|e|e.to_string())?;
    fs::write(dir.join("lib.rs"),table_source(w)?).map_err(|e|e.to_string())?;
    let lock=dir.join("Cargo.lock");
    if let Some(from)=[app.join("Cargo.lock"),game.join("Cargo.lock")].into_iter().find(|p|p.is_file()){
        if !lock.exists(){fs::copy(from,lock).map_err(|e|e.to_string())?;}
    }
    Ok((dir.join("Cargo.toml"),dirs))
}
fn darwin_platform(target:&str)->Option<(&'static str,&'static str,&'static str,&'static str)>{
    let raw=k::bytes(|d|k::at_world_platform(target.as_bytes(),d)).unwrap();
    let values=k::strings(&raw);
    let word=|i:usize|->&'static str{match values[i].as_str(){
        "arm64"=>"arm64","x86_64"=>"x86_64","ios"=>"ios","ios-simulator"=>"ios-simulator","16.0"=>"16.0","13.0"=>"13.0","macos"=>"macos","iphoneos"=>"iphoneos","iphonesimulator"=>"iphonesimulator","macosx"=>"macosx",_=>unreachable!()
    }};
    (!values.is_empty()).then(||(word(0),word(1),word(2),word(3)))
}
fn ld_r_args(archive:&Path,isolated:&Path,arch:&str,platform:&str,minimum:&str,sdk:&str)->Vec<String>{
    k::strings(&k::bytes(|d|k::at_world_ld(&k::display(archive),&k::display(isolated),arch.as_bytes(),platform.as_bytes(),minimum.as_bytes(),sdk.as_bytes(),d)).unwrap())
}
#[cfg(test)]
#[path="world_tests.rs"]
mod tests;

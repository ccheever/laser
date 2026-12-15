use super::k;
use crate::Result;
use std::{path::{Path,PathBuf},collections::BTreeSet,ops::Range,fs};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum WorldRendererPolicy { Baked,None }

pub(super) fn bake_target_name(target:&str)->Result<&'static str>{
    let b=k::bytes(|d|k::at_world_bake_target(target.as_bytes(),d))?;
    Ok(match b.as_slice(){b"ios-sim"=>"ios-sim",b"ios"=>"ios",b"macos"=>"macos",_=>unreachable!()})
}
pub(super) fn shader_bundle_filename(i:usize)->String {
    k::as_text(k::bytes(|d|k::at_world_filename(i as u64,false,d)).unwrap())
}
pub(super) fn asset_bundle_filename(i:usize)->String {
    k::as_text(k::bytes(|d|k::at_world_filename(i as u64,true,d)).unwrap())
}
pub(super) fn merged_encoded_rustflags(encoded:Option<&str>,plain:Option<&str>,extra:&[&str])->String{
    let args=k::frame(extra);
    k::as_text(k::bytes(|d|k::at_world_flags(encoded.unwrap_or_default().as_bytes(),plain.unwrap_or_default().as_bytes(),&args,d)).unwrap())
}
fn manifest(dir:&Path,pkg:&str,assets:bool)->Result<u8>{
    let path=dir.join("Cargo.toml");
    let r=fs::read_to_string(&path);
    let failed=r.is_err();
    let s=r.unwrap_or_else(|e|e.to_string());
    let example=!assets && !failed && dir.join("examples/bake_shaders.rs").is_file();
    Ok(k::tape(s.len(),|e,t,d| k::at_world_renderer(s.as_bytes(),pkg.as_bytes(),&k::display(&path),example,assets,failed,e,t,d))?[0])
}
pub(super) fn resolve_renderer_policy(dir:&Path,pkg:&str)->Result<WorldRendererPolicy>{
    Ok(match manifest(dir,pkg,false)?{0=>WorldRendererPolicy::Baked,1=>WorldRendererPolicy::None,_=>unreachable!()})
}
pub(super) fn world_requires_assets(dir:&Path,pkg:&str)->Result<bool>{Ok(manifest(dir,pkg,true)?!=0)}
pub(super) fn verify_asset_bundle_magic(s:&[u8],pkg:&str,path:&Path)->Result<()>{
    k::bytes(|d|k::at_world_bundle(true,false,s,pkg.as_bytes(),&k::display(path),d)).map(drop)
}
pub(super) fn require_verifier_success(ok:bool,pkg:&str,target:&str,path:&Path)->Result<()>{
    k::bytes(|d|k::at_world_bundle(false,ok,target.as_bytes(),pkg.as_bytes(),&k::display(path),d)).map(drop)
}
pub(super) fn expected_world_exports(s:&str)->Result<BTreeSet<String>> {
    Ok(k::strings(&k::bytes(|d|k::at_world_exports(s.as_bytes(),d))?).into_iter().collect())
}
pub(super) fn verify_isolated_exports(s:&str, expected:&BTreeSet<String>)->Result<()> {
    let want=k::frame(expected);
    k::bytes(|d|k::at_world_verify(s.as_bytes(),&want,d)).map(drop)
}
pub(super) fn audit_archive_symbols(s:&str)->Result<usize>{
    Ok(k::as_text(k::bytes(|d|k::at_world_symbols(s.as_bytes(),d))?).parse().unwrap())
}
pub(super) fn find_embedded_ranges(s:&[u8],blobs:&[Vec<u8>])->Vec<Range<usize>>{
    let b=k::frame(blobs);
    let data=k::bytes(|d|k::at_world_ranges(s,&b,d)).unwrap();
    let word=|w:&[u8]|u32::from_le_bytes(w.try_into().unwrap()) as usize;
    data.chunks_exact(8).map(|v|word(&v[..4])..word(&v[4..])).collect()
}
pub(super) fn audit_object_bytes(s:&[u8],excluded:&[Range<usize>],markers:&[&str])->Result<()>{
    let ranges:Vec<u8>=excluded.iter().flat_map(|p|[p.start as u32,p.end as u32]).flat_map(u32::to_le_bytes).collect();
    let names=k::frame(markers);
    k::bytes(|d|k::at_world_audit(s,&ranges,&names,d)).map(drop)
}
pub(super) fn derive_world_dev_markers(dirs:&[PathBuf])->Vec<String>{
    let mut stack:Vec<_>=dirs.iter().map(|p|p.join("src")).collect();
    let mut files=vec![];
    while let Some(dir)=stack.pop(){
        if let Ok(entries)=fs::read_dir(dir){
            for entry in entries.flatten(){
                let p=entry.path();
                if p.is_dir(){stack.push(p)}
                else if p.extension().is_some_and(|ext|ext=="rs"){
                    if let Ok(s)=fs::read(p){files.push(s);}
                }
            }
        }
    }
    let data=k::frame(&files);
    k::strings(&k::bytes(|d|k::at_world_markers(&data,d)).unwrap())
}
#[cfg(test)]
#[path="world_audit_tests.rs"]
mod tests;

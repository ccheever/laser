// A successful inspection yields one opaque row. The next host operation
// consumes exactly the fields selected by K.
fn image_row(path:&Path,name:&str,version:Option<&str>,arch:&str,fat:bool,id:&str,deps:&[u8])->Vec<u8>{
    use super::bridge::field;
    let mut bytes=vec![];
    for item in [path.to_str().unwrap(),name,version.unwrap_or(""),arch] {field(&mut bytes,item);}
    bytes.push(fat.into());
    field(&mut bytes,id);
    bytes.extend(u32::try_from(deps.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(deps);
    bytes
}

fn stage_images(root:&Path,images:&[u8])->Result<(),String>{
    use super::bridge::{self,ffi,take};
    use std::os::unix::ffi::OsStrExt;
    fn next<'a>(s:&mut &'a [u8])->&'a Path{
        Path::new(std::ffi::OsStr::from_bytes(take(s)))
    }
    let dir=root.as_os_str().as_bytes();
    let mut data=u32::try_from(dir.len()).unwrap().to_le_bytes().to_vec();
    data.extend(dir);
    data.extend(images);
    let commands=bridge::write(|dst|ffi::at_packages_stage(0,&data,dst))?;
    let mut s=commands.as_slice();
    while let Some((&op,rest))=s.split_first(){
        s=rest;
        match op {
            0=>return Err(std::str::from_utf8(s).unwrap().to_owned()),
            1=>{
                let source=next(&mut s);
                let dest=next(&mut s);
                if dest.is_symlink()||dest.exists(){
                    return Err(bridge::text(|dst|ffi::at_packages_stage(1,dest.to_string_lossy().as_bytes(),dst)));
                }
                super::super::resident::copy_dir(source,dest,false)?;
            }
            2=>std::os::unix::fs::symlink(next(&mut s),next(&mut s)).map_err(|e|e.to_string())?,
            3=>{
                let path=next(&mut s);
                if path.is_dir(){fs::remove_dir_all(path).map_err(|e|e.to_string())?;}
            }
            4=>{
                let mut argv=["";6];
                for item in &mut argv{*item=std::str::from_utf8(take(&mut s)).unwrap();}
                tool(&argv)?;
            }
            _=>unreachable!()
        }
    }
    Ok(())
}

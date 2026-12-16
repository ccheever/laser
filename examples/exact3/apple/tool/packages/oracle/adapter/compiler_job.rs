// Each byte requests one synchronous effect or one K computation.
// On an OS failure the current host operation propagates its original
// error, ending the job before another request can be performed.
fn requests(mode:u8,s:&[u8])->Vec<u8>{
    super::bridge::validated(|dst|super::bridge::ffi::at_packages_reuse(mode,s,dst))
}
pub(in crate::build) fn cache_flags(out:&Path)->Result<Vec<String>>{
    Ok(super::bridge::strings(&cache_bytes(out)?))
}
fn cache_bytes(out:&Path)->Result<Vec<u8>>{
    let mut answer=vec![];
    for op in requests(0,&[]){
        match op{
            1=>answer=driver_bytes(out,0,&run("xcrun",&probe(0,""))?,&[]),
            _=>unreachable!()
        }
    }
    Ok(answer)
}
pub(in crate::build) fn sdk_directory(out:&Path,name:&str,host:&mut Vec<String>)->Result<PathBuf>{
    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    let raw=super::bridge::validated(|dst|super::bridge::ffi::at_packages_sdk_directory(
        out.as_os_str().as_bytes(),name.as_bytes(),dst));
    let path=PathBuf::from(std::ffi::OsString::from_vec(raw));
    for op in requests(1,&[]){
        match op{
            3=>fs::create_dir_all(&path).map_err(|e|e.to_string())?,
            4=>host.extend(probe(2,&path.display().to_string())),
            _=>unreachable!()
        }
    }
    Ok(path)
}
pub fn clock_object(out:&Path,args:&[String])->Result<PathBuf>{
    let mut command=vec![];
    for op in requests(2,&[]){
        match op{
            2=>command=driver(out,1,&run("xcrun",&probe(1,""))?,args),
            5=>{run("xcrun",&command)?;}
            _=>unreachable!()
        }
    }
    Ok(artifact(out,0))
}
pub fn host_object(out:&Path,args:&[String],sources:&[PathBuf])->Result<PathBuf>{
    host_job(4,out,args,sources).map(|(_,p)|p)
}
#[cfg(test)]
fn host_command(out:&Path,args:&[String],sources:&[PathBuf])->Result<(Vec<String>,PathBuf)>{
    host_job(3,out,args,sources)
}
fn host_job(mode:u8,out:&Path,args:&[String],sources:&[PathBuf])->Result<(Vec<String>,PathBuf)>{
    let api=artifact(out,1);
    let path=artifact(out,2);
    let mut bytes=vec![];
    for op in requests(mode,&[]){
        match op{
            6=>super::bridge::interfaces(out,&api)?,
            7=>{
                let mut s=u32::try_from(args.len()).unwrap().to_le_bytes().to_vec();
                let raw=out.as_os_str().as_encoded_bytes();
                s.extend(u32::try_from(raw.len()).unwrap().to_le_bytes());
                s.extend(raw);
                for dir in [api.as_path(),path.as_path()]{
                    super::bridge::field(&mut s,&dir.display().to_string());
                }
                for arg in args{super::bridge::field(&mut s,arg);}
                for src in sources{super::bridge::field(&mut s,&src.display().to_string());}
                bytes=super::bridge::validated(|dst|super::bridge::ffi::at_host_object(0,&s,dst));
            }
            _=>unreachable!()
        }
    }
    let mut input=u32::try_from(bytes.len()).unwrap().to_le_bytes().to_vec();
    input.extend_from_slice(&bytes);
    let mut compile=false;
    for op in requests(mode+2,&bytes){
        match op{
            8=>input.extend(cache_bytes(out)?),
            9=>compile=true,
            _=>unreachable!()
        }
    }
    let command=super::bridge::strings(&requests(7,&input));
    if compile{run_swift(&command,out)?;}
    Ok((command,path))
}

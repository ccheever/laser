use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self,Write};
use std::os::unix::ffi::{OsStringExt,OsStrExt};
use std::sync::atomic::{AtomicU64,Ordering};
static NEXT_STAGE_NONCE:AtomicU64=AtomicU64::new(1);
include!(concat!(env!("ORDER_LIB"),"/constants.rs"));

#[derive(Default)]
struct Host {
    path:PathBuf,
    candidate:PathBuf,
    file:Option<fs::File>,
    bytes:Vec<u8>,
    job:[u64;18],
}
impl Host {
    fn new(path:&Path)->Self{
        let mut h=Host{path:path.into(),..Default::default()};
        h.job[0]=1;
        h
    }
    fn effect(&mut self,data:&[u8],d:&mut [u64;8])->io::Result<()>{
        match d[2] {
            24=>if let Some(p)=std::env::var_os(ORDER_FILE_ENV) {
                d[4]=1;
                d[7]=p.len() as u64;
                self.path=p.into()
            },
            4=>{
                let meta=fs::metadata(&self.path)?;
                d[6]=if meta.is_file(){3}else{0};
                d[7]=meta.len()
            }
            8=>{
                self.bytes=fs::read(&self.path)?;
                d[7]=self.bytes.len() as u64;
            }
            6=>fs::create_dir_all(&self.path)?,
            28=>{
                let pid=std::process::id() as u64;
                let nonce=NEXT_STAGE_NONCE.fetch_add(1,Ordering::Relaxed);
                let raw=output(|dst|at_ordering_candidate(self.path.as_os_str().as_bytes(),pid,nonce,dst));
                self.candidate=OsString::from_vec(raw).into();
            }
            2=>self.file=Some(OpenOptions::new().write(true).create_new(true).open(&self.candidate)?),
            13=>{
                let buf=&data[self.job[14] as usize..][..self.job[15] as usize];
                d[4]=self.file.as_mut().unwrap().write(buf)? as u64;
            }
            17=>self.file.as_mut().unwrap().flush()?,
            9=>fs::remove_file(&self.candidate)?,
            3=>drop(self.file.take()),
            _=>unreachable!()
        }
        Ok(())
    }
    fn drive(&mut self,mut op:u32,data:&[u8])->Result<u64>{
        let mut error=String::new();
        while op!=0 {
            assert_eq!(op as u64,self.job[11]);
            let mut d=[0;8];
            d[..4].copy_from_slice(&self.job[9..13]);
            if let Err(e)=self.effect(data,&mut d){
                d[4]=u64::MAX;
                d[5]=e.raw_os_error().unwrap_or(0) as u64;
                d[6]=match e.kind(){
                    io::ErrorKind::AlreadyExists=>1,
                    io::ErrorKind::Interrupted=>2,
                    _=>0,
                };
                if self.job[4]==0{error=e.to_string()}
            } else if op==13 && d[4]==0 {
                error="failed to write whole buffer".into()
            }
            op=at_ordering_resume(&mut self.job,&d,false).unwrap();
        }
        let code=self.job[4] as u32;
        if code!=0{
            let path=if self.candidate.as_os_str().is_empty(){&self.path}else{&self.candidate};
            return Err(failure(code,path.to_string_lossy().as_bytes(),error.as_bytes(),0,0));
        }
        Ok(self.job[8])
    }
    fn validated(self)->Result<ValidatedOrderFile>{
        ValidatedOrderFile::parse_bytes(self.bytes,&self.path.to_string_lossy())
    }
}
impl ValidatedOrderFile{
    pub fn load(path:&Path)->Result<Self>{
        let mut h=Host::new(path);
        let op=at_ordering_load(&mut h.job).unwrap();
        assert_eq!(h.drive(op,&[])?,1);
        h.validated()
    }
    pub fn stage_private(&self,dir:&Path)->Result<StagedOrderFile>{
        let mut h=Host::new(dir);
        let op=at_ordering_stage(&mut h.job,self.bytes.len() as u32).unwrap();
        assert_eq!(h.drive(op,&self.bytes)?,3);
        Ok(StagedOrderFile{host:h,symbols:self.symbols.clone()})
    }
}
pub struct StagedOrderFile{host:Host,symbols:Vec<String>}
fn unpack<const N:usize>(frame:Vec<u8>)->[String;N]{
    String::from_utf8(frame).unwrap().splitn(N,'\0').map(str::to_owned).collect::<Vec<_>>().try_into().unwrap()
}
impl StagedOrderFile{
    pub fn path(&self)->&Path{&self.host.candidate}
    pub fn linker_args(&self)->[String;4]{
        unpack(output(|dst|at_ordering_args(self.path().to_string_lossy().as_bytes(),dst)))
    }
    pub fn verify_link_map(&self,link_map:&Path)->Result<()>{
        let mut h=Host::new(link_map);
        let op=at_ordering_read_map(&mut h.job).unwrap();
        assert_eq!(h.drive(op,&[])?,2);
        verify_link_map_order(&h.bytes,&self.symbols)
    }
}
impl Drop for StagedOrderFile{
    fn drop(&mut self){
        let op=at_ordering_release(&mut self.host.job).unwrap();
        let _=self.host.drive(op,&[]);
    }
}
fn stage(mut h:Host,op:u32,out:&Path,args:&mut Vec<String>)->Result<Option<StagedOrderFile>>{
    if h.drive(op,&[])?==0{return Ok(None)}
    let staged=h.validated()?.stage_private(out)?;
    args.extend(staged.linker_args());
    Ok(Some(staged))
}
pub fn stage_optional(path:Option<&Path>,out:&Path,args:&mut Vec<String>)->Result<Option<StagedOrderFile>>{
    let mut h=Host::new(path.unwrap_or(Path::new("")));
    let op=at_stage_optional(&mut h.job,path.is_some(),h.path.as_os_str().len().try_into().unwrap()).unwrap();
    stage(h,op,out,args)
}
pub fn stage_if_configured(out:&Path,args:&mut Vec<String>)->Result<Option<StagedOrderFile>>{
    let mut h=Host::default();
    let op=at_ordering_configured(&mut h.job).unwrap();
    stage(h,op,out,args)
}
pub fn append_link_tail(out:&Path,executable:&Path,args:&mut Vec<String>)->Result<Option<StagedOrderFile>>{
    args.extend(unpack::<8>(output(|dst|at_append_link_tail(false,out.to_string_lossy().as_bytes(),dst))));
    let staged=stage_if_configured(out,args)?;
    args.extend(unpack::<2>(output(|dst|at_append_link_tail(true,executable.to_string_lossy().as_bytes(),dst))));
    Ok(staged)
}

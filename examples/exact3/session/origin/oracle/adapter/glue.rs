use ses_origin_bindings::*;
use std::os::unix::ffi::OsStrExt;

fn message(tag:u32,name:&str,path:&Path,id:&str,detail:&str,file:&Path,generated:&Path)->String {
    let path=path.to_string_lossy();
    let file=file.to_string_lossy();
    let generated=generated.to_string_lossy();
    let emit=|dst:&mut[u8]| ses_origin_message(tag,name.as_bytes(),path.as_bytes(),id.as_bytes(),detail.as_bytes(),file.as_bytes(),generated.as_bytes(),dst).unwrap();
    let mut bytes=vec![0;emit(&mut []) as usize];
    assert_eq!(emit(&mut bytes),bytes.len() as u64);
    String::from_utf8(bytes).unwrap()
}
fn simple(tag:u32)->String {
    message(tag,"",Path::new(""),"","",Path::new(""),Path::new(""))
}
fn at(tag:u32,name:&str,path:&Path,why:&str)->String {
    message(tag,name,path,"",why,Path::new(""),Path::new(""))
}
pub(crate) fn rendered(app:&Path,app_id:&str,refused:StartRefused)->String {
    use exact_partition_writer::Refused;
    let mut name=refused.name;
    let mut file=PathBuf::new();
    let mut generated=PathBuf::new();
    let mut detail=String::new();
    let tag=match refused.why {
        Why::Envelope(s)=>{detail=s;0},
        Why::NoAppId=>1,
        Why::Catalog(s)=>{detail=s;2},
        Why::Engine(s)=>{detail=s;3},
        Why::AccountDirectory=>4,
        Why::AccountSource(s)=>{detail=s;5},
        Why::Store(r)=>match r {
            r @ Refused::Partition(exact_collection_door::OriginRefusal::ProductLinks{..})=>{detail=r.to_string();12},
            Refused::Store(ByteRefusal::DifferentStoreKind{found})=>{detail=found.to_string();13},
            Refused::Store(ByteRefusal::DifferentPartition)=>14,
            Refused::Store(ByteRefusal::Busy)=>15,
            other=>{detail=other.to_string();6}
        },
        Why::Descriptor=>7,
        Why::OtherApp{app:stored,name:kept}=>{
            name=kept.into_string();
            detail=stored.into_string();
            file=app.join("app.json");
            let g=app.join(".shells/app.json");
            if g.is_file(){generated=g;}
            8
        },
        Why::Relative=>9,
        Why::AccountKey=>10,
        Why::Silent=>11,
    };
    message(tag,&name,&refused.path,app_id,&detail,&file,&generated)
}

fn checked_app_id<'a>(app:&Path,compiled:&'a contract::CompiledCollection)->Result<&'a str,String> {
    let name=&compiled.plan.declaration().name;
    let id=&compiled.plan.plan().app_id;
    let path=app.join("app.json");
    let mut bytes=Vec::new();
    match std::fs::read_to_string(&path) {
        Err(e) if e.kind()==io::ErrorKind::NotFound=>{},
        Err(e)=>return Err(at(26,"",&path,&e.to_string())),
        Ok(text)=>{
            bytes.resize(text.len(),0);
            let mut cursor=[0];
            let n=ses_origin_manifest(text.as_bytes(),&mut cursor,&mut bytes).unwrap();
            if n<0 {
                let mut buf=[0;160];
                let size=ses_origin_error(text.as_bytes(),(-n) as u32,cursor[0],&mut buf).unwrap();
                return Err(at(26,"",&path,std::str::from_utf8(&buf[..usize::try_from(size).unwrap()]).unwrap()))
            }
            bytes.truncate(n as usize);
        }
    }
    match ses_origin_identity(&bytes,id.as_bytes()).unwrap(){
        0=>Ok(id),
        1=>Err(at(1,name,&path,"")),
        2=>{
            let generated=app.join(".shells/app.json");
            let read=if generated.is_file(){generated}else{path};
            Err(message(16,name,&read,id,std::str::from_utf8(&bytes).unwrap(),&read,Path::new("")))
        }
        _=>unreachable!()
    }
}

fn metadata_kind(result:io::Result<std::fs::Metadata>)->(u32,String) {
    let kind=match result {
        Ok(m) if m.is_dir()=>1,
        Ok(m) if m.is_file()=>2,
        Ok(m) if m.is_symlink()=>3,
        Ok(_)=>4,
        Err(e) if e.kind()==io::ErrorKind::NotFound=>0,
        Err(e)=>return (5,e.to_string())
    };
    (kind,String::new())
}

fn validate_directory(name:&str,path:&Path)->Result<(),String> {
    let bytes=path.as_os_str().as_bytes();
    let mut op=ses_origin_directory(0,0,true,bytes).unwrap();
    let mut normalized=vec![0;bytes.len()];
    let mut len=0;
    let mut leaf=true;
    let mut detail=String::new();
    loop {
        if op==31 && len==0 {
            len=usize::try_from(ses_origin_path(bytes,&mut normalized).unwrap()).unwrap();
        }
        let current=Path::new(std::ffi::OsStr::from_bytes(&normalized[..len]));
        let (kind,why)=match op {
            0=>return Ok(()),
            30=>metadata_kind(path.metadata()),
            31=>metadata_kind(current.symlink_metadata()),
            32=>(current.exists() as u32,String::new()),
            33=>{
                len=ses_origin_parent(&normalized[..len]).unwrap() as usize;
                if len==0 {return Ok(())}
                leaf=false;
                op=31;
                continue
            }
            20=>return Err(at(op,name,path,&current.to_string_lossy())),
            _=>return Err(at(op,name,path,&detail)),
        };
        detail=why;
        op=ses_origin_directory(op,kind,leaf,&[]).unwrap();
    }
}

fn complete(q:&mut SesRequest,payload:u32) {
    let c=SesCompletion{session:q.session,epoch:q.epoch,serial:q.serial,resource:q.resource,payload,..Default::default()};
    assert!(ses_origin_pump(q,&c).unwrap())
}

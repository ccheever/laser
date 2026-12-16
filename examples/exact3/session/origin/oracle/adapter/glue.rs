use ses_origin_bindings::*;
use std::os::unix::ffi::OsStrExt;

fn message(tag:u32,name:&str,path:&Path,id:&str,detail:&str,file:&Path,generated:&Path)->String {
    if tag==16 && (detail.len()>u32::MAX as usize/4 || id.len()>u32::MAX as usize/4) {
        let mut answer=message(160,name,path,"","",file,generated);
        answer.push_str(detail);
        answer.push_str(&message(161,"",path,"","",file,generated));
        answer.push_str(id);
        answer.push_str(&message(162,"",path,"","",file,generated));
        return answer
    }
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

fn checked_app_id<'a>(app: &Path, compiled: &'a contract::CompiledCollection) -> Result<&'a str,String> {
    let name = &compiled.plan.declaration().name;
    let id = &compiled.plan.plan().app_id;
    let path = app.join("app.json");
    let read = std::fs::read_to_string(&path);
    let (status,text) = match &read {
        Ok(text) => (0,text.as_bytes()),
        Err(e) if e.kind()==io::ErrorKind::NotFound => (1,&[][..]),
        Err(_) => (2,&[][..]),
    };
    const PAGE:usize=1024*1024;
    let (tag,buf)=if status==0 && (text.len()>PAGE || id.len()>PAGE) {
        paged_id(text,id.as_bytes(),PAGE)
    } else {
        let mut bytes=vec![0; text.len().max(128)];
        let result=ses_origin_read(status,text,&id.as_bytes()[..id.len().min(PAGE)],&mut bytes).unwrap();
        bytes.truncate(result.count as usize);
        (result.tag,bytes)
    };
    let detail=std::str::from_utf8(&buf).unwrap();
    match tag {
        0 => Ok(id),
        1 => Err(at(1,name,&path,"")),
        16 => {
            let generated=app.join(".shells/app.json");
            let file=if generated.is_file(){generated}else{path};
            Err(message(16,name,&file,id,detail,&file,Path::new("")))
        },
        26 => Err(at(26,"",&path,detail)),
        28 => Err(at(26,"",&path,&read.unwrap_err().to_string())),
        _ => unreachable!(),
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

fn validate_directory(name: &str, path: &Path) -> Result<(),String> {
    let bytes = path.as_os_str().as_bytes();
    let mut normalized = vec![0; bytes.len()];
    let mut walk = SesOriginWalk::default();
    let (mut kind,mut detail) = (0,String::new());
    loop {
        let op = ses_origin_directory(&mut walk,kind,bytes,&mut normalized).unwrap();
        let current = Path::new(std::ffi::OsStr::from_bytes(&normalized[..walk.length as usize]));
        (kind,detail) = match op {
            0 => return Ok(()),
            30 => metadata_kind(path.metadata()),
            31 => metadata_kind(current.symlink_metadata()),
            32 => (current.exists() as u32,String::new()),
            20 => return Err(at(op,name,path,&current.to_string_lossy())),
            _ => return Err(at(op,name,path,&detail)),
        };
    }
}

fn complete(q:&mut SesRequest,payload:u32) {
    let c=SesCompletion{session:q.session,epoch:q.epoch,serial:q.serial,resource:q.resource,payload,..Default::default()};
    assert!(ses_origin_pump(q,&c).unwrap())
}

fn failure(q: &mut SesRequest, name:&str, path:&Path, detail:Result<String,StartRefused>, app:&Path, id:&str) -> String {
    let c=SesCompletion{session:q.session,epoch:q.epoch,serial:q.serial,resource:q.resource,status:2,..Default::default()};
    assert!(ses_origin_pump(q,&c).unwrap());
    match q.payload {
        6 | 11 => at(q.payload,name,path,&detail.ok().unwrap()),
        30 => detail.ok().unwrap(),
        31 => rendered(app,id,detail.unwrap_err()),
        _ => unreachable!()
    }
}

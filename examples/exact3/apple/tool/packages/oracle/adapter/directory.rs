use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path,PathBuf};

fn path_field(s:&mut Vec<u8>,path:&Path) {
    let bytes=path.as_os_str().as_bytes();
    s.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    s.extend(bytes);
}
fn path_at(s:&[u8],p:usize)->&Path {
    let size=u32::from_le_bytes(s[p..p+4].try_into().unwrap()) as usize;
    Path::new(std::ffi::OsStr::from_bytes(&s[p+4..p+4+size]))
}

fn perform(path:&Path,flag:u64,swift:bool,entry:&mut bool)->io::Result<Vec<u8>>{
    let mut buf=Vec::new();
    match flag {
        0=>buf.push(if swift{path.exists()}else{path.try_exists()?} as u8),
        1|2|5=>buf.extend(path.canonicalize()?.as_os_str().as_bytes()),
        3=>buf.push(path.is_symlink() as u8),
        4=>{
            let iter=path.read_dir()?;
            *entry=true;
            for item in iter { path_field(&mut buf,&item?.path()); }
        }
        6=>buf.push(if path.is_dir(){1}else if path.is_file(){2}else{0}),
        _=>unreachable!()
    }
    Ok(buf)
}

pub(super) fn directory(app:&Path,root:&Path,swift:bool)->Result<Vec<PathBuf>,String>{
    let mut s=Vec::new();
    path_field(&mut s,app);
    path_field(&mut s,root);
    let mut req=[0;8];
    let step=if swift{ffi::at_discover_swift_sources}else{ffi::at_packages_entries};
    let mut out=Vec::new();
    let mut seq=0;
    // Private synchronous log. No other request shares this generation.
    loop {
        let n=step(1,&s,&mut req,&mut out).map_err(|e|format!("{e:?}"))?;
        if n<0 {
            out.resize(u32::try_from(-n).map_err(|_|"invalid directory log")? as usize,0);
            continue;
        }
        assert_eq!((req[0],req[1]),(1,seq));
        if req[2]==0 {
            out.truncate(n as usize);
            if req[7]!=0 {return Err(String::from_utf8(out).unwrap());}
            let mut result=vec![];
            let mut p=0;
            while p<out.len(){
                let path=path_at(&out,p);
                result.push(path.to_owned());
                p+=4+path.as_os_str().as_bytes().len();
            }
            return Ok(result);
        }
        let mut entry=false;
        let path=path_at(&s,req[4] as usize);
        let (status,errno,data)=match perform(path,req[7],swift,&mut entry){
            Ok(v)=>(0,0,v),
            Err(e)=>(if entry{2}else{1},e.raw_os_error().unwrap_or(1) as u64,e.to_string().into_bytes())
        };
        let offset=s.len() as u64+64;
        for x in [req[0],seq,req[2],req[3],status,errno,offset,data.len() as u64] {
            s.extend(x.to_le_bytes());
        }
        s.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
        s.extend(data);
        seq+=1;
    }
}

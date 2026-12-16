use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path,PathBuf};

fn path_field(s:&mut Vec<u8>,path:&Path) {
    raw_field(s,path.as_os_str().as_bytes());
}
fn raw_field(s:&mut Vec<u8>,v:&[u8]){
    s.extend((v.len() as u32).to_le_bytes());
    s.extend_from_slice(v);
}

// K owns the slot contents, probing sequence, equality and resize decision.
// The driver lends the path identified by a one-based collision handle.
fn visit(slots:&mut [u64],seen:&[PathBuf],id:usize,path:&Path)->Result<u32,String>{
    let mut q=[id as u64,0,0];
    for _ in 0..=slots.len(){
        let prior=if q[1]==0{&[][..]}else{seen[q[1] as usize-1].as_os_str().as_bytes()};
        let op=ffi::at_packages_visit(path.as_os_str().as_bytes(),prior,slots,&mut q)
            .map_err(|e|format!("{e:?}"))?;
        if op!=2{return Ok(op);}
    }
    Err("invalid directory index".into())
}

fn directory_index(slots:&mut Vec<u64>,seen:&mut Vec<PathBuf>,path:&Path,insert:bool)->Result<bool,String>{
    let id=if insert{seen.len()+1}else{0};
    loop{
        match visit(slots,seen,id,path)?{
            0=>{if insert{seen.push(path.to_owned());}return Ok(false);}
            1=>return Ok(true),
            3=>{
                let capacity=slots.len().saturating_mul(2).min(u32::MAX as usize);
                if capacity<=slots.len(){return Err("directory index capacity".into());}
                *slots=vec![0;capacity];
                for (i,p) in seen.iter().enumerate(){
                    if visit(slots,seen,i+1,p)?!=0{return Err("invalid directory index".into());}
                }
            }
            _=>return Err("invalid directory index".into()),
        }
    }
}

fn publish_paths(mut paths:Vec<PathBuf>)->Result<Vec<PathBuf>,String>{
    let mut next=Vec::with_capacity(paths.len());
    let mut q=[1u64,0,0,1,0];
    loop{
        let bytes=|i:u64|paths.get(i as usize).map_or(&[][..],|p|p.as_os_str().as_bytes());
        match ffi::at_packages_order(paths.len() as u64,bytes(q[2]),bytes(q[3]),&mut q)
            .map_err(|e|format!("{e:?}"))?{
            0=>return Ok(paths),
            1=>next.push(std::mem::take(&mut paths[q[4] as usize])),
            2=>{std::mem::swap(&mut paths,&mut next);next.clear();}
            _=>return Err("invalid directory ordering request".into()),
        }
    }
}

pub(super) fn directory(app:&Path,root:&Path,swift:bool)->Result<Vec<PathBuf>,String>{
    use std::fs;
    let mut stack:Vec<std::vec::IntoIter<fs::DirEntry>>=Vec::new();
    let mut seen=Vec::new();
    let mut slots=vec![0;16];
    let mut pages=vec![Vec::new()];
    let mut req=[0u64;9];
    req[0]=1;
    let step=if swift{ffi::at_discover_swift_sources}else{ffi::at_packages_entries};
    let mut base=PathBuf::new();
    let mut path=root.to_owned();
    let mut canon=root.to_owned();
    let mut frame=vec![];
    let mut error=vec![];
    let mut seq=0;
    loop{
        let mut entry=false;
        let reply:io::Result<u64>=match req[2]{
            0=>Ok(0),
            1=>if swift{Ok(root.exists() as u64)}else{root.try_exists().map(u64::from)},
            2=>{path=app.to_owned();app.canonicalize().map(|p|{base=p;0})}
            3=>root.canonicalize().map(|p|{canon=p;0}),
            4=>{base=canon.clone();Ok(canon.is_dir() as u64)}
            5=>canon.read_dir().and_then(|iter|{
                entry=true;
                iter.collect::<io::Result<Vec<_>>>().map(|v|{stack.push(v.into_iter());0})
            }),
            6=>Ok(if let Some(item)=stack.last_mut().unwrap().next(){path=item.path();1}else{0}),
            7=>path.canonicalize().map(|p|{canon=p;0}),
            8|14=>Ok(path.is_symlink() as u64),
            9=>Ok(if canon.is_dir(){1}else if canon.is_file(){2}else{0}),
            10|11=>Ok(directory_index(&mut slots,&mut seen,&canon,req[2]==10)? as u64),
            12=>Ok(0),
            13=>{stack.pop();Ok(!stack.is_empty() as u64)}
            _=>return Err("invalid directory request".into()),
        };
        frame.clear();
        for p in [&base,&path,&canon]{path_field(&mut frame,p);}
        req[4]=(stack.len()==1) as u64;
        req[8]=seq;
        match reply{
            Ok(value)=>{req[3]=value;req[5]=0;raw_field(&mut frame,&[]);}
            Err(e)=>{req[3]=0;req[5]=if entry{2}else{1};raw_field(&mut frame,e.to_string().as_bytes());}
        }
        let n=loop{
            let n=step(1,&frame,&mut req,&mut error).map_err(|e|format!("{e:?}"))?;
            if n>=0{break n as usize;}
            error.resize(u32::try_from(-n).map_err(|_|"invalid directory frame")? as usize,0);
        };
        seq+=1;
        if req[1]!=seq{return Err("invalid directory sequence".into());}
        if req[2]==12{
            if pages.last().unwrap().len()+n>65536 {pages.push(Vec::new());}
            pages.last_mut().unwrap().extend_from_slice(&error[..n]);
        }
        if req[2]==0{
            if req[7]!=0{return Err(String::from_utf8_lossy(&error[..n]).into_owned());}
            let mut result=Vec::new();
            let mut terminal=[0u64;10];
            terminal[..8].copy_from_slice(&req[..8]);
            terminal[8]=seq;
            let mut spans=Vec::new();
            for page in pages{
                terminal[9]=(page.len()/4) as u64;
                spans.resize(8*(page.len()/4),0);
                let n=step(1,&page,&mut terminal,&mut spans).map_err(|e|format!("{e:?}"))?;
                for pair in spans[..usize::try_from(n).map_err(|_|"invalid path page")?].chunks_exact(8){
                    let start=u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
                    let len=u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize;
                    result.push(PathBuf::from(std::ffi::OsStr::from_bytes(&page[start..start+len])));
                }
            }
            return publish_paths(result);
        }
    }
}

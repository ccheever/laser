use super::walk_abi;
use std::{fs, path::Path};

// The host holds live OS iterators. K alone decides when to open,
// advance, inspect, read, close and publish.
pub(super) fn app_text(root:&Path)->String {
    let mut path=root.to_path_buf();
    let mut dirs=Vec::<fs::ReadDir>::new();
    let mut state=[0;3];
    let mut answer=Vec::new();
    let mut dst=Vec::new();
    let mut data=Vec::new();
    let mut reply=0;
    loop {
        let request=walk_abi::cli_app_text(reply,&data,&mut state,&mut dst).unwrap();
        data.clear();
        reply=0;
        match request {
            0=>break,
            1=>if let Ok(d)=fs::read_dir(&path) {dirs.push(d);reply=1},
            2=>match dirs.last_mut().unwrap().next(){
                Some(Ok(entry))=>{path=entry.path();reply=1},
                Some(Err(_))=>reply=2,
                None=>{}
            },
            3=>{
                reply=u32::from(path.is_dir());
                data.extend_from_slice(path.file_name().unwrap().as_encoded_bytes());
            }
            4=>{
                if let Ok(bytes)=fs::read(&path){data=bytes;reply=1}
                dst.resize(data.len()+1,0);
            }
            5=>{dirs.pop().unwrap();}
            6=>answer.extend_from_slice(&dst[..state[2] as usize]),
            _=>panic!("invalid app_text request {request}"),
        }
    }
    String::from_utf8(answer).unwrap()
}

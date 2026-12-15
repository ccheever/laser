pub(crate) fn owned_kept(dir:&Path,(out,whole):(Vec<String>,bool),last:&std::cell::RefCell<Vec<String>>)->Vec<String>{
    use crate::fe_packet::{put,Reader};
    let mut paths=Vec::new();
    for path in &out{put(&mut paths,path)}
    let split=paths.len().try_into().unwrap();
    if !whole {for path in last.borrow().iter(){put(&mut paths,path)}}
    let mut dst=vec![0;paths.len()+1];
    let mut log=Vec::new();
    let mut request=[0;9];
    // A synchronous stack-scoped handle. No prior replies survive a call.
    loop{
        let n=crate::fe::cli_owned_kept(&paths,split,whole,1,1,&log,&mut request,&mut dst).unwrap();
        if n != -4 {
            let mut r=Reader(&dst[..usize::try_from(n).unwrap()]);
            let replace=r.byte();
            let mut result=Vec::new();
            while !r.0.is_empty(){result.push(r.string())}
            if replace==1{*last.borrow_mut()=result.clone()}
            return result
        }
        let [session,generation,seq,21,0,0,start,len,0]=request else {panic!("invalid metadata request")};
        let path=std::str::from_utf8(&paths[start as usize..(start+len) as usize]).unwrap();
        log.extend([session,generation,seq,u64::from(dir.join(path).is_file()),0,0,0,0,0]);
    }
}

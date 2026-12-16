// All scratch arrays cross a u32-length ABI, including the wider
// publication workspaces. Stop retrying when that capacity is exhausted.
pub(crate) fn grow_slice(n:usize)->usize {
    let next=n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next>n,"K slice capacity exhausted");
    next
}

fn fold_words(f:u32,tags:[u32;3],s:&str,t:&str,x:u64,y:u64)->([u64;2],String) {
    let mut dst=vec![0;64];
    let mut scalar=[0;2];
    loop {
        let n=lower_abi::web_lower_fold(f,tags[0],tags[1],tags[2],s.as_bytes(),t.as_bytes(),x,y,&mut scalar,&mut dst).unwrap();
        if n == -1 {dst.resize(crate::lowering::grow_slice(dst.len()),0);continue}
        dst.truncate(usize::try_from(n).unwrap());
        return (scalar,String::from_utf8(dst).unwrap())
    }
}

fn plan_facts(data:&[u8],bodies:&[u32],flags:&[u8])->Vec<u8> {
    let mut offsets=vec![0;flags.len()+1];
    let mut ops=vec![0;64];
    let mut dst=vec![0;flags.len()];
    loop {
        let n=lower_abi::web_lower_plan_facts(data,bodies,flags,&mut offsets,&mut ops,&mut dst).unwrap();
        if n == -1 {ops.resize(crate::lowering::grow_slice(ops.len()),0);continue}
        assert_eq!(n,flags.len() as i64);
        return dst
    }
}
fn mapped(rows:&mut [u32],root:u32,dimension:bool,text:&str,names:&str,spans:&[u32])->String {
    let mut dst=vec![0;32];
    loop {
        let n=lower_abi::web_lower_mapped(rows,root,dimension,text.as_bytes(),names.as_bytes(),spans,&mut dst).unwrap();
        if n == -1 {dst.resize(crate::lowering::grow_slice(dst.len()),0); continue}
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap()
    }
}
fn checked_number(js:&str,prop:&str,signed:bool)->String {
    let mut dst=vec![0;(js.len()+prop.len()+128).min(u32::MAX as usize)];
    let n=lower_abi::web_lower_checked_number(js.as_bytes(),prop.as_bytes(),signed,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
fn template_slot(js:&str)->String {
    let mut dst=vec![0;(js.len()+8).min(u32::MAX as usize)];
    let n=lower_abi::web_lower_template_slot(js.as_bytes(),&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}

fn artifact_plan(text:&str,workspace:bool,target:bool,docs:bool)->(u32,Vec<String>){
    let mut n=text.len().max(128);
    loop {
        let mut out=vec![0;n];
        let result=art_abi::lo_artifacts_plan(text.as_bytes(),workspace,target,docs,&mut vec![0;n],&mut vec![0;n],&mut out).unwrap();
        if result==u64::MAX-1 {n=evidence::grow(n);continue}
        let mut input=&out[..result as u32 as usize];
        let mut args=vec![];
        while !input.is_empty() {
            let len=u32::from_le_bytes(input[..4].try_into().unwrap()) as usize;
            args.push(std::str::from_utf8(&input[4..4+len]).unwrap().to_owned());
            input=&input[4+len..];
        }
        return ((result>>32) as u32,args)
    }
}
fn artifact_frame(words:&[&str])->Vec<u8>{
    let mut result=vec![];
    for word in words {
        result.extend_from_slice(&u32::try_from(word.len()).unwrap().to_le_bytes());
        result.extend_from_slice(word.as_bytes());
    }
    result
}

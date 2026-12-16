fn append_span(text:&mut Vec<u8>, bytes:&[u8]) -> u64 {
    let start=u32::try_from(text.len()).unwrap();
    text.extend_from_slice(bytes);
    (u64::from(start)<<32)|u64::from(u32::try_from(bytes.len()).unwrap())
}

fn scope_digest([first,second]:[&[u8];2])->String {
    let text=[first,second].concat();
    let mut hex=[0;64];
    let mut tmp=vec![0;text.len()+16];
    let n=k::lo_checks_scope(&text,first.len().try_into().unwrap(),&mut tmp,&mut hex).unwrap();
    assert_eq!(n,tmp.len() as u64);
    String::from_utf8(hex.to_vec()).unwrap()
}

fn revision_key(inputs:&Inputs,identity:&str)->String {
    let mut text=identity.as_bytes().to_vec();
    let mut names=Vec::with_capacity(inputs.len());
    let mut prints=Vec::with_capacity(inputs.len());
    for (name,input) in inputs {
        names.push(append_span(&mut text,name.as_bytes()));
        prints.push(append_span(&mut text,input.fingerprint.as_bytes()));
    }
    let mut hex=[0;64];
    let mut tmp=vec![0;text.len()];
    let n=k::lo_checks_key(&text,identity.len().try_into().unwrap(),&names,&prints,&mut tmp,&mut hex).unwrap();
    assert!(n<=tmp.len() as u64);
    String::from_utf8(hex.to_vec()).unwrap()
}

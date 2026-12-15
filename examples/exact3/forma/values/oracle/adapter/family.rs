pub fn family_names(value:&str)->Result<Vec<String>,FoldError>{
    let mut bytes=vec![0;256];
    loop {
        let n=laser_forma::forma_family_names(value.as_bytes(),&mut bytes).unwrap();
        if n==u32::MAX {bytes.resize(bytes.len()*2,0);continue}
        bytes.truncate(n as usize);break
    }
    let mut input=bytes.as_slice();
    fn word(s:&mut &[u8])->usize{
        let (num,tail)=s.split_at(4);*s=tail;
        u32::from_le_bytes(num.try_into().unwrap()) as usize
    }
    let tag=word(&mut input);
    if tag!=0 {
        let id=match tag{1=>"lower-font-family-list",2=>"lower-font-family-generic",3=>"lower-font-family-wide",_=>unreachable!()};
        return fail(id,std::str::from_utf8(input).unwrap());
    }
    let mut out=vec![];
    while !input.is_empty(){
        let len=word(&mut input);
        let (first,tail)=input.split_at(len);input=tail;
        out.push(String::from_utf8(first.to_vec()).unwrap());
    }
    Ok(out)
}

fn read_memo(out:&Path)->Memo{
    let mut memo=Memo::default();
    let (mut bytes,mut record)=(vec![],vec![]);
    let mut words=[0;3];
    let mut name=[0;24];
    let mut state=[0;4];
    let mut failed=false;
    loop{
        let op=ab_bridge::ab_restore(&bytes,failed,&mut state,&mut words,&mut name).unwrap();
        failed=false;
        match op{
            1|2=>{
                let path=std::str::from_utf8(&name[..state[2]as usize]).unwrap();
                let dst=if op==1{&mut bytes}else{&mut record};
                match std::fs::read(out.join(path)){
                    Ok(data)=>*dst=data,
                    Err(_)=>failed=true,
                }
            }
            3=>{
                let [key,digest,size]=words;
                memo.0.insert(key,Made{digest,clips:vec![],source:[size as u32,(size>>32)as u32],
                    record:std::mem::take(&mut record).into()});
            }
            4=>return memo,
            _=>unreachable!(),
        }
    }
}

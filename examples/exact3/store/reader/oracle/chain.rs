
#[test]
fn harvest_native_chain(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var("CHAIN").unwrap()).unwrap();
    let mut emit=|tag:u8,b:&[u8],out:&[u64]|{
        f.write_all(&[tag]).unwrap();
        for n in [b.len(),out.len()]{f.write_all(&(u32::try_from(n).unwrap()).to_le_bytes()).unwrap();}
        f.write_all(b).unwrap();
        for v in out {f.write_all(&v.to_le_bytes()).unwrap();}
    };
    let s=selector();
    emit(0,&s,&[]);
    for hs in [[head(3,1),head(3,1)],[head(5,1),head(4,1)],[head(4,1),head(5,1)],
        [slot(HEAD,[8;16],9,1),slot(HEAD,STORE,u64::MAX,1)],[head(2,2),head(1,1)]]{
        let b=slots(hs);
        let mut want=Vec::new();
        if let Some(h)=native_head(&s,&b){
            want.extend([h.generation,h.root,h.next.into(),h.logs[0].into(),h.logs[1].into(),h.files[0].into(),h.files[1].into()]);
            want.extend(h.identities);want.extend(h.frames);want.extend(h.ends);
            want.extend([h.commit,h.durable,h.synced.into()]);
        }
        emit(1,&b,&want);
        let image=Image::from([("0".into(),b.clone())]);
        let outcome=read_native(7,&s,&image);
        let (tag,bytes)=crate::kcheck::expected(&outcome);
        assert!(bytes.is_empty());
        emit(2,&b,&[tag as u64]);
    }
    let ids=ids(9);
    let mut logs=alloc::vec![sessions(false),sessions(true),first_unit(&ids)];
    for extra in [0,10]{
        let mut log=first_unit(&ids);
        let at=begin(&mut log,&ids,10);
        let mut data=record(&[97;100]);
        data.resize(data.len()+extra,0);
        copied(&mut log,&ids,10,at,UNIT,&data);
        if extra!=0{log.resize(log.len().next_multiple_of(UNIT),0);}
        logs.push(log);
    }
    let mut x=0x12345678u32;
    for i in 0..16{
        let mut b=logs[i%2].clone();
        x^=x<<13;x^=x>>17;x^=x<<5;
        let at=x as usize%b.len();
        b[at]^=1;
        logs.push(b);
    }
    for b in logs{
        let mut want=Vec::new();
        match native_log_end(STORE,9,UNIT,&b){
            Ok((end,clean))=>want.extend([0,end as u64,clean.into()]),
            Err(o)=>want.push(crate::kcheck::expected(&o).0.into())
        }
        emit(3,&b,&want);
        if let Ok(view)=unpacked(&b,&ids,Chain::Sound){
            emit(4,&b,&view.iter().copied().map(u64::from).collect::<Vec<_>>());
        }
    }
    // Offsets on each side of the file's end and of 2^32 (AUDIT finding 3).
    let one=first_unit(&ids);
    let mut torn=one.clone();
    torn[40]^=1;
    let long=sessions(false);
    let n=long.len() as u64;
    for (b,froms) in [
        (&one,alloc::vec![0u64,1,4095,4096,4097,8192,4294836224,4294836225,4294967295,4294967296,1u64<<40]),
        (&torn,alloc::vec![4096,4294967296]),
        (&long,alloc::vec![n-4096,n-1,n,n+1,4294836224,4294963200,4294967295,4294967296]),
    ]{
        for from in froms{
            let mut want=alloc::vec![from];
            match native_log_end(STORE,9,from as usize,b){
                Ok((end,clean))=>want.extend([0,end as u64,clean.into()]),
                Err(o)=>want.push(crate::kcheck::expected(&o).0.into())
            }
            emit(5,b,&want);
        }
    }
}

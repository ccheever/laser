#[test]
fn harvest_images() {
    use std::io::Write;
    let mut out=std::fs::File::create(std::env::var("IMAGES").unwrap()).unwrap();
    let s=selector();
    let mut emit=|mode:u32,image:&Image,prior:&[u8],outcome:Outcome,calls:u32|{
        let (status,bytes)=crate::kcheck::expected(&outcome);
        writeln!(out,"{mode} {status} {calls} {} {} {}",bytes.len(),prior.len(),image.len()).unwrap();
        out.write_all(&s).unwrap();
        out.write_all(&bytes).unwrap();
        out.write_all(prior).unwrap();
        for (k,v) in image {
            writeln!(out,"{} {}",k.len(),v.len()).unwrap();
            out.write_all(k.as_bytes()).unwrap();
            out.write_all(v).unwrap();
        }
    };
    let slots_a=slots([head(3,1),head(4,1)]);
    let slots_b=slots([head(5,1),head(4,1)]);
    let log=first_unit(&ids(6));
    let mut sqlite=alloc::vec![0;72];
    sqlite[..16].copy_from_slice(b"SQLite format 3\0");
    sqlite[68..].copy_from_slice(b"EXST");
    for (name,b) in [
        ("selector",vec![]),("selector.stage",s.clone()),("selector.stage",vec![5]),
        ("store.sqlite",vec![]),("store.sqlite-new",sqlite),("0",slots_a[..16].to_vec()),
        ("0102030405060708090a0b0c0d0e0f00.stage/l2",log[..16].to_vec()),
        ("0102030405060708090a0b0c0d0e0f00/l02",log[..16].to_vec()),
        ("+0",vec![1]),("00",vec![2]),("4294967296",vec![]),("資料",vec![])
    ] {
        let image=Image::from([(name.into(),b)]);
        emit(2,&image,&[],crate::read_numbered_directory(image.clone()),0);
    }
    for b in [slots_a.clone(),slots_b.clone(),slots_a[..24576].to_vec(),vec![0;48],vec![0;28672]]{
        let mut image=Image::from([("0".into(),b),("l2".into(),log.clone())]);
        emit(0,&image,&[],read_native(7,&s,&image),0);
        emit(1,&image,&[],read_native_synced(7,&s,&image),0);
        for with_log in [true,false]{
            if !with_log{image.remove("l2");}
            let mut reads=0;
            let answer=read_native_moving(7,&s,2,||{
                reads+=1;
                if reads==1{Image::from([("0".into(),slots_a.clone())])}else{image.clone()}
            });
            emit(3,&image,&slots_a,answer,reads);
        }
    }

    // Duplicate heads and an unrelated sealed slot with another version
    // distinguish synced selection from ordinary decode.
    let mut conflicting=slots([head(3,1),head(3,1)]);
    conflicting[6*UNIT..6*UNIT+16].copy_from_slice(&s[..16]);
    let image=Image::from([("0".into(),conflicting)]);
    emit(0,&image,&[],read_native(7,&s,&image),0);
    emit(1,&image,&[],read_native_synced(7,&s,&image),0);
}

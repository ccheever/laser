use super::*;
fn word(bytes:&mut &[u8],n:usize)->u64{
    let mut buf=[0;8];
    buf[..n].copy_from_slice(&bytes[..n]);
    *bytes=&bytes[n..];
    u64::from_le_bytes(buf)
}
fn num(bytes:&mut &[u8])->u32 {word(bytes,4) as u32}
fn list(bytes:&mut &[u8],n:u32)->Vec<u32>{(0..n).map(|_|num(bytes)).collect()}

pub(super) fn decode(code:u32,mut b:&[u8])->Outcome {
    use Rule::*;
    match code {
        0=>Outcome::New,
        2=>Outcome::NotAByteStore,
        3=>Outcome::DifferentStoreKind{found:StoreKind::NativeFileDirectory},
        4=>Outcome::DifferentStoreKind{found:StoreKind::Sqlite},
        65536..=131071=>Outcome::Unsupported{format:code as u16},
        10..=20=>Outcome::CannotRecover([NoManifest,Manifest,Missing,Header,FirstUnit,LostFlushed,Entries,Sequence,RunFooter,RunIndex,RunBlock][code as usize-10]),
        1=>{
            let epoch=word(&mut b,8);
            let last_commit=word(&mut b,8);
            let id=num(&mut b);
            let (r,l,d,count)=(num(&mut b),num(&mut b),num(&mut b),num(&mut b));
            let runs=list(&mut b,r);
            let logs=list(&mut b,l);
            let debris=list(&mut b,d);
            let rows=(0..count).map(|_|{
                let (k,v)=(num(&mut b) as usize,num(&mut b) as usize);
                let row=(b[..k].to_vec(),b[k..k+v].to_vec());
                b=&b[k+v..];
                row
            }).collect();
            Outcome::Store(Store{epoch,last_commit,reserved:(id!=0).then_some(id),runs,logs,debris,rows})
        },
        _=>panic!("K transport status {code}")
    }
}

pub(super) fn read(files:&Files)->Outcome {
    let mut input=Vec::new();
    let mut dir=Vec::new();
    for (&id,b) in files{
        dir.extend([id,u32::try_from(b.len()).unwrap()]);
        input.extend(b);
    }
    let mut dst=alloc::vec![0;36+dir.len()*2+input.len()*2];
    decode(kchecks::sr_read(&input,&dir,&mut dst).unwrap(),&dst)
}

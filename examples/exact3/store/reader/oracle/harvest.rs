use crate::{Files,Outcome};
use std::vec::Vec;
pub fn packed(files:&Files)->(Vec<u8>,Vec<u32>){
    let mut input=Vec::new();
    let mut directory=Vec::new();
    for (&id,bytes) in files {
        directory.extend([id,u32::try_from(bytes.len()).unwrap()]);
        input.extend(bytes);
    }
    (input,directory)
}
pub fn expected(outcome:&Outcome)->(u32,Vec<u8>){
    let mut v=Vec::new();
    let code=match outcome{
        Outcome::New=>0,
        Outcome::NotAByteStore=>2,
        Outcome::Unsupported{format}=>65536+u32::from(*format),
        Outcome::DifferentStoreKind{found}=>2+*found as u32,
        Outcome::CannotRecover(rule)=>10+*rule as u32,
        Outcome::Store(s)=>{
            v.extend(s.epoch.to_le_bytes());
            v.extend(s.last_commit.to_le_bytes());
            v.extend(s.reserved.unwrap_or_default().to_le_bytes());
            for n in [s.runs.len(),s.logs.len(),s.debris.len(),s.rows.len()] {
                v.extend((u32::try_from(n).unwrap()).to_le_bytes());
            }
            for id in s.runs.iter().chain(&s.logs).chain(&s.debris){v.extend(id.to_le_bytes());}
            for (k,val) in &s.rows {
                v.extend((u32::try_from(k.len()).unwrap()).to_le_bytes());
                v.extend((u32::try_from(val.len()).unwrap()).to_le_bytes());
                v.extend(k);
                v.extend(val);
            }
            1
        }
    };
    (code,v)
}
pub fn read(files:&Files)->Outcome{
    use std::{io::Write, sync::{Mutex,OnceLock},fs::File};
    static STREAM:OnceLock<Mutex<File>>=OnceLock::new();
    let answer=crate::read(files);
    let (input,dir)=packed(files);
    let (code,bytes)=expected(&answer);
    let mut dst=STREAM.get_or_init(||Mutex::new(File::create(std::env::var("VECTORS").unwrap()).unwrap())).lock().unwrap();
    for word in [u32::try_from(dir.len()).unwrap(),u32::try_from(input.len()).unwrap(),code,u32::try_from(bytes.len()).unwrap()].into_iter().chain(dir){
        dst.write_all(&word.to_le_bytes()).unwrap();
    }
    dst.write_all(&input).unwrap();
    dst.write_all(&bytes).unwrap();
    answer
}

#[test]
fn all_images(){
    for case in crate::cases_tests::cases().iter().chain(&crate::cases_tests::bounds()){
        assert_eq!(read(&case.files()),case.want);
    }
    let mut x=0x5154deadu32;
    for n in [0,1,7,8,15,16,35,36,183,184,185,4095,4096,4097]{
        for id in [0,1,2,u32::MAX] {
            let mut bytes=std::vec![0;n];
            read(&Files::from([(id,bytes.clone())]));
            for v in &mut bytes {
                x^=x<<13; x^=x>>17; x^=x<<5;
                *v=x as u8;
            }
            read(&Files::from([(id,bytes)]));
        }
    }
}

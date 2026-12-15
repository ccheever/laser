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
                v.extend((n as u32).to_le_bytes());
            }
            for id in s.runs.iter().chain(&s.logs).chain(&s.debris){v.extend(id.to_le_bytes());}
            for (k,val) in &s.rows {
                v.extend((k.len() as u32).to_le_bytes());
                v.extend((val.len() as u32).to_le_bytes());
                v.extend(k);
                v.extend(val);
            }
            1
        }
    };
    (code,v)
}
pub fn read(files:&Files)->Outcome{
    let answer=crate::read(files);
    let (input,dir)=packed(files);
    let (code,mut bytes)=expected(&answer);
    bytes.push(0xbe);
    let mut output=std::vec![0xbe;bytes.len()];
    let got=kchecks::sr_read(&input,&dir,&mut output);
    assert_eq!(got,Ok(code),"directory {dir:?}");
    let difference=bytes.iter().zip(&output).position(|(a,b)|a!=b);
    assert_eq!(difference,None,"directory {dir:?}");
    answer
}

#[test]
fn all_images(){
    for case in crate::cases_tests::cases().iter().chain(&crate::cases_tests::bounds()){
        std::println!("checking {}",case.name);
        let files=case.files();
        assert_eq!(read(&files),case.want);
        if let Outcome::Store(_)=case.want{
            let (input,dir)=packed(&files);
            let mut dst=[99;35];
            assert_eq!(kchecks::sr_read(&input,&dir,&mut dst),Ok(21));
            assert_eq!(dst,[99;35]);
        }
    }
    std::println!("{} cases plus bounds",crate::cases_tests::cases().len());
}

use std::path::Path;
use crate::hex;
// Preserve the private walk body. Only the test seed is projected.
#[derive(Clone,Copy)]
struct Seeds(bool);
enum Seed {WalkEntryError}
impl Seeds {fn has(self,_:Seed)->bool{self.0}}

pub fn harvest(){
    let base=std::path::PathBuf::from(std::env::var_os("S").unwrap()).join("walk");
    for (i,names) in [vec!["zz","a","B","z",".hidden","longest-filename","aa"],
        vec!["λ","9","a","漢字",".ignored"],vec![".hidden"],vec![],vec!["solo"],vec!["a","b"]].into_iter().enumerate(){
        let dir=base.join(i.to_string());
        if dir.exists(){std::fs::remove_dir_all(&dir).unwrap();}
        std::fs::create_dir_all(&dir).unwrap();
        let mut input=vec![];
        for name in names{
            std::fs::write(dir.join(name),name.as_bytes()).unwrap();
            input.extend(name.as_bytes());
            input.push(0);
        }
        let mut files=vec![];
        let error=walk(&dir,"",&mut files,Seeds(i==5)).err();
        if let Some(e)=&error{assert!(e.contains("seeded directory entry error"));}
        let mut output=vec![];
        for (name,bytes) in files{
            assert_eq!(name.as_bytes(),bytes);
            output.extend(bytes);
            output.push(0);
        }
        println!("walk {} {} {}",error.is_some(),hex(&input),hex(&output));
    }
}

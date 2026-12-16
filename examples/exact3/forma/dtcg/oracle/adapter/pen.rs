//! Import a Pencil document through its K reader and the shared planner.
use super::{word,Read,planned,plan};
use crate::{Design,Diagnostic,View,Vocab,k};

/// Plan the named Pencil document against this design and vocabulary.
pub fn import_with(file:&str,text:&str,prefix:&str,design:&Design,vocab:&Vocab)->Result<super::Import,Vec<Diagnostic>>{
    import_within(file,text,prefix,design,vocab,crate::budget::IMPORT)
}

#[doc(hidden)]
pub fn import_within(file:&str,text:&str,prefix:&str,design:&Design,vocab:&Vocab,limit:u64)->Result<super::Import,Vec<Diagnostic>>{
    let _work=crate::budget::Work::begin(limit);
    let mut tape=vec![0;text.len()];
    let mut room=1024usize;
    let (data,notes)=crate::budget::import_loan(|state|loop{
        let mut data=vec![0;room];
        let mut notes=vec![0;room];
        let n=k::forma_pen_read(file.as_bytes(),text.as_bytes(),prefix.as_bytes(),state,
            &mut tape,&mut vec![0;room],&mut vec![0;room/4],&mut vec![0;room/4],
            &mut vec![0;room/4],&mut vec![0;room/4],&mut vec![0;room/4],
            &mut vec![0;room],&mut vec![0;room],&mut notes,&mut data).unwrap();
        if n==u32::MAX{room=room.checked_mul(2).unwrap();continue}
        if word(&data,0)!=0{return Err(plan::refusal(&data[4..n as usize]))}
        let mut v=View(&notes[4..word(&notes,0)]);
        let mut result=vec![];
        while !v.0.is_empty(){result.push(v.text())}
        return Ok((data,result))
    })?;
    let mut import=planned(Read(data),prefix,design,vocab)?;
    import.notes=notes;
    Ok(import)
}

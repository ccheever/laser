pub(crate) fn sample_decisions(files:&[(String,String)],prefix:&str,design:&Design)->Vec<(Vec<u8>,Vec<u8>)>{
    use crate::samples::{u,field};
    let data=match read(files){Ok(data)=>data,Err(_)=>return Vec::new()};
    let mut answers=None;
    let _=kinds::take_replies();
    let _=plan::decisions(data,prefix,design,&mut answers);
    let _=kinds::take_replies();
    let mut cases=Vec::new();
    let mut limits=vec![1000000];
    while let Some(limit)=limits.pop(){
        let data=read(files).unwrap();
        let (result,cost)=crate::budget::measured(limit,||plan::decisions(data,prefix,design,&mut answers));
        let mut x=limit.to_le_bytes().to_vec();
        field(&mut x,prefix);
        let d=crate::dpwire::design(design,&crate::Vocab::default());
        u(&mut x,d.len() as u32);
        x.extend(d);
        let mut history=Vec::new();
        for (key,answer) in kinds::take_replies(){
            field(&mut history,&key);
            match answer{
                None=>u(&mut history,0),
                Some(text)=>{u(&mut history,text.len() as u32+1);history.extend(text.as_bytes());}
            }
        }
        u(&mut x,history.len() as u32);
        x.extend(history);
        let mut out=match result{
            Ok(out)=>{
                for why in answers.as_ref().unwrap(){
                    match why{
                        None=>u(&mut x,0),
                        Some(text)=>{u(&mut x,text.len() as u32+1);x.extend(text.as_bytes());}
                    }
                }
                out
            }
            Err(d)=>{
                assert_eq!(d.len(),1);
                let mut out=vec![];
                u(&mut out,1);u(&mut out,d[0].line);u(&mut out,d[0].col);
                field(&mut out,d[0].id);field(&mut out,&d[0].message);
                out
            }
        };
        if limit==1000000 && cost>0{
            limits=vec![cost,cost-1,cost/2,cost.saturating_sub(3),cost.saturating_sub(8)];
            limits.sort();
            limits.dedup();
        }
        out.extend(cost.to_le_bytes());
        cases.push((x,out));
    }
    cases
}

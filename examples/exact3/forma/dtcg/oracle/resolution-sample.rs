// Run the original tuple resolver with a shared work limit across the
// sequence. Repeated paths observe its real type and colour caches.
pub(crate) fn sample_resolution(defs:&[Def],names:&BTreeMap<String,String>,ops:&[(u32,&str)],limit:u64)
    ->(Vec<u8>,Vec<u8>){
    use crate::samples::{u,field,json_wire};
    let winners=defs.iter().enumerate().map(|(i,d)|(d.path.as_str(),i)).collect();
    let mut r=Resolve{defs,w:&winners,names,memo:HashMap::new(),types:RefCell::new(HashMap::new())};
    let mut x=limit.to_le_bytes().to_vec();
    let mut out=Vec::new();
    let _=kinds::take_replies();
    let (_,total)=crate::budget::measured(limit,||{
        for &(op,path) in ops {
            u(&mut x,op);
            field(&mut x,path);
            let mut v=vec![];
            let (_,cost)=crate::budget::measured(limit,||{
                let mut active=BTreeSet::from([path.to_owned()]);
                match op{
                    0=>match r.type_of(path){
                        Some(s)=>{u(&mut v,0);v.extend(s.as_bytes());}
                        None=>u(&mut v,1),
                    },
                    1=>match r.raw(path,&mut active){
                        Ok(value)=>{u(&mut v,0);json_wire(&value,&mut v);}
                        Err(why)=>{u(&mut v,1);v.extend(why.as_bytes());}
                    },
                    _=>match r.seen(path,&mut active){
                        Ok((a,b,referenced))=>{
                            u(&mut v,0);
                            field(&mut v,&a);
                            field(&mut v,&b);
                            if let Some(target)=referenced{
                                u(&mut v,1+target.len() as u32);
                                v.extend(target.as_bytes());
                            }else{u(&mut v,0);}
                        }
                        Err(why)=>{u(&mut v,1);v.extend(why.as_bytes());}
                    }
                }
            });
            let replies=kinds::take_replies();
            u(&mut x,replies.len() as u32);
            for (key,answer) in replies{
                field(&mut x,&key);
                if let Some(text)=answer{
                    u(&mut x,1+text.len() as u32);
                    x.extend(text.as_bytes());
                }else{u(&mut x,0);}
            }
            u(&mut out,v.len() as u32);
            out.extend(v);
            out.extend(cost.to_le_bytes());
        }
    });
    out.extend(total.to_le_bytes());
    (x,out)
}

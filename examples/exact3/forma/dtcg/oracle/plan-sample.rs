    use crate::samples::{field,u};
    let mut out=Vec::new();
    u(&mut out,0);
    u(&mut out,tuples.len() as u32);
    for (t,w) in tuples.iter().zip(&winners){
        field(&mut out,&tuple_name(t,has_scheme,&axes));
        u(&mut out,w.len() as u32);
        for (&path,&index) in w{
            u(&mut out,index as u32);
            field(&mut out,path);
            field(&mut out,names.get(path).map_or("",String::as_str));
        }
    }
    u(&mut out,defs.len() as u32);
    for (i,d) in defs.iter().enumerate(){
        if unused.contains(&i){
            u(&mut out,0);
        }else if let Some(path)=collided.get(&d.path){
            u(&mut out,1);
            field(&mut out,path);
        }else{
            u(&mut out,2);
            field(&mut out,&names[&d.path]);
        }
        u(&mut out,winners.iter().any(|w|w.get(d.path.as_str())==Some(&i)) as u32);
    }
    Ok(out)
}

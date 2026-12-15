    let mut answer=vec![];
    fn u(d:&mut Vec<u8>,v:u32){d.extend(v.to_le_bytes())}
    fn label(d:&mut Vec<u8>,s:&str){u(d,s.len() as u32);d.extend(s.as_bytes())}
    let tuples=c.axes();c.dials();c.declare();
    let deep=c.kinds();
    assert!(deep.is_none());
    if let Some(n)=tuples{
        for (i,t) in design.tokens.iter().enumerate(){
            c.whens(t);
            if c.refused[i]{continue}
            for j in 0..n{
                u(&mut answer,1);u(&mut answer,i as u32);u(&mut answer,j as u32)
            }
            for j in 0..=t.whens.len(){
                u(&mut answer,2);u(&mut answer,i as u32);u(&mut answer,j as u32)
            }
            u(&mut answer,3);u(&mut answer,i as u32);
            let mut text=vec![];
            match c.role_key(&t.name.value){
                Some((role,row))=>{label(&mut text,&row);label(&mut text,&role)}
                None=>label(&mut text,&t.name.value)
            }
            u(&mut answer,text.len() as u32);answer.extend(text);
        }
        if c.errors.is_empty() && !design.dials.is_empty(){u(&mut answer,4)}
        c.exports()
    }
    u(&mut answer,0);
    c.errors.extend_from_slice(extra);
    let accepted=c.errors.is_empty() && design.dials.iter().all(|d|c.dials.contains_key(d.name.value.as_str()));
    u(&mut answer,accepted as u32);
    (answer,c.finish())
}

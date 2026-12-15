use exact_plan::Plan;

pub fn word(v:&mut Vec<u8>,x:usize){v.extend(u32::try_from(x).unwrap().to_le_bytes())}
pub fn bytes(v:&mut Vec<u8>,x:&[u8]){word(v,x.len());v.extend(x)}
pub fn string(v:&mut Vec<u8>,x:&str){bytes(v,x.as_bytes())}
pub fn input(s:&str)->Vec<u8>{let mut v=vec![];string(&mut v,s);v}

pub fn tables(p:&Plan)->Vec<u8>{
    let mut v=vec![];
    word(&mut v,p.locales.len());
    for l in &p.locales{
        string(&mut v,p.str(l.name));
        string(&mut v,p.str(l.format));
        word(&mut v,l.texts.len as usize);
        for i in l.texts.iter(){
            let t=&p.texts[i.0 as usize];
            string(&mut v,p.str(t.key));
            string(&mut v,p.str(t.text));
        }
    }
    v
}
pub fn validation(p:&Plan)->Vec<u8>{
    let mut v=tables(p);
    for o in [p.locale,p.format]{
        if let Some(id)=o{
            let s=p.slot(id);
            word(&mut v,id.0 as usize);
            v.extend([p.type_(s.ty).kind as u8,s.owner.is_some() as u8,s.late as u8,s.persist as u8]);
        }else{v.extend([255;8])}
    }
    v
}
pub const BAD:[(&str,&str);5]=[("header","locale"),("locales","name"),("header","format"),("locales","format"),("locales","texts")];

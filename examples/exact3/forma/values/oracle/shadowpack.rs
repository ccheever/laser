fn shadow_data(value:&str)->(Vec<u8>,Vec<Item>){
    let mut s=vec![];
    let mut flat=vec![];
    let parts=crate::shadow::split(value);
    s.extend((parts.len() as u32).to_le_bytes());
    s.extend((value.len() as u32).to_le_bytes());s.extend(value.as_bytes());
    for (index,part) in std::iter::once(value).chain(parts).enumerate(){
        match crate::css::parse(part){
            Ok(items)=>{
                let mut body=vec![];
                qitems(&mut body,&items);
                qreply(&mut s,(0,body));
                if index!=0 {flat.extend(items)}
            }
            Err(e)=>{
                let tag=match crate::css::refusal_id(part,&e){
                    "forma-syntax"=>6,"forma-value-size"=>7,"forma-value-depth"=>10,_=>unreachable!()
                };
                qreply(&mut s,(tag,e.into_bytes()))
            }
        }
    }
    (s,flat)
}
fn shadow_answer(v:&crate::fold::Named)->(u32,Vec<u8>){
    if let crate::fold::Named::Shadow(s)=v{return (if s.text{11}else{9},vec![])}
    qanswer(v)
}
struct ShadowView<'a>{
    bytes:Vec<u8>,names:Vec<(u32,&'a str)>,lengths:Vec<&'a ShadowLength>,
}
fn shadow_view<'a>(op:u32,rows:&'a [Shadow],one:Option<&'a ShadowLength>)->ShadowView<'a>{
    let count=rows.len()+usize::from(one.is_some());
    let mut bytes=(count as u32).to_le_bytes().to_vec();
    let mut names=vec![];let mut lengths=vec![];
    for (inset,ls,color) in rows.iter().map(|r|(r.inset,r.lengths.as_slice(),r.color.as_ref()))
        .chain(one.map(|v|(false,std::slice::from_ref(v),None))){
        let text=color.map(|v|if op==44 {v.css()}else{String::new()});
        bytes.extend((inset as u32).to_le_bytes());
        bytes.extend((ls.len() as u32).to_le_bytes());
        bytes.extend(text.as_ref().map_or(0,|s|s.len() as u32+1).to_le_bytes());
        for l in ls{
            lengths.push(l);
            match l{
                ShadowLength::Px(n)=>qreply(&mut bytes,(2,n.to_le_bytes().to_vec())),
                ShadowLength::Base(r)=>{
                    let mut body=vec![];
                    if op==44 || op==48 {body.extend(r.css().as_bytes())}
                    if op==45 {
                        for key in r.bases(){
                            names.push(((bytes.len()+8+body.len()) as u32,key));
                            body.extend((key.len() as u32).to_le_bytes());body.extend(key.as_bytes())
                        }
                    }
                    qreply(&mut bytes,(6,body))
                }
            }
        }
        if let Some(text)=text{bytes.extend(text.as_bytes())}
    }
    ShadowView{bytes,names,lengths}
}

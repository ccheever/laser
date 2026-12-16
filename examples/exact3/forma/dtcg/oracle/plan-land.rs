    use crate::samples::{field,u};
    let mut out=Vec::new();
    u(&mut out,0);
    let source:BTreeSet<_>=names.keys().chain(collided.keys()).map(String::as_str).collect();
    let kinds=["color","length","number","box-shadow","text-shadow","duration","easing","type","family"];
    for (token,path) in tokens.iter().zip(made.iter()){
        u(&mut out,source.iter().position(|s|s==path).unwrap() as u32);
        u(&mut out,kinds.iter().position(|&k|k==token.kind.unwrap_or("color")).unwrap() as u32);
        field(&mut out,&token.name);
        field(&mut out,&token.value);
        u(&mut out,token.whens.len() as u32);
        for (conditions,value) in &token.whens{
            u(&mut out,conditions.len() as u32);
            for (axis,mode) in conditions{
                field(&mut out,axis);
                field(&mut out,mode);
            }
            field(&mut out,value);
        }
    }
    if answers.is_none(){
        *answers=Some(other::refused(&tokens,(&axes,&owned),design,&crate::Vocab::default()).unwrap());
    }
    let why=answers.clone().unwrap();

#[test]
fn fe_comment_boundary_inputs(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_COMMENTS").unwrap()).unwrap();
    let key=("S".to_string(),"hover".to_string(),"color".to_string());
    let other=("S".to_string(),"hover".to_string(),"opacity".to_string());
    for text in [
        "style S\n  :hover // keep\n    color=\"//\"\n",
        "style S\n  :hover\n    color=\"//\" // keep",
        "style S\n  :hover\n    color=\"//\"",
        "style S\n  :hover // keep\n    color=\"red\"\n    opacity=1\n",
        "style S\n  :active // keep\n    opacity=1\n  :hover\n    color=\"red\"",
        "style S\n  :hover\n    // preserved\n    color=\"red\"\n",
        "style T\n  color=\"red\"",
        "syntax error",
    ] {
        if text!="syntax error"{contract_syntax::parse(text).unwrap();}
        for removed in [vec![key.clone()],vec![other.clone(),key.clone()],vec![("T".to_string(),key.1.clone(),key.2.clone())]] {
            let (names,attrs,batch)=comment_projection(text,&key,&removed);
            writeln!(f,"{}",json!([text,names,attrs,batch,commented(text,&key,&removed) as u32])).unwrap();
        }
    }
}

#[test]
fn fe_boundary_inputs(){
    use std::io::Write;
    use serde_json::json;
    let mut f=std::fs::File::create(std::env::var_os("FE_ROWS").unwrap()).unwrap();
    let text="style S\n  color=\"red\"\n  opacity=0.5\n";
    let parsed=contract_syntax::parse(text).unwrap();
    let source=&parsed.styles[0].attrs;
    let digest=contract::plan_digest(text.as_bytes());
    for choices in [&[0i32,1][..],&[1,0],&[0,0],&[0,0,-1],&[-1],&[]]{
        let rows:Vec<_>=choices.iter().map(|&i|{
            let a=&source[i.unsigned_abs() as usize];
            AtRow{line:a.span.line,col:a.span.col,sha256:if i<0{"wrong".into()}else{digest.clone()},
                row:a.name.clone(),state:None,value:if i==0{"\"blue\"".into()}else{"0.7".into()}}
        }).collect();
        let mut hashes=String::new();
        let mut places=Vec::new();
        for r in &rows {
            places.extend([r.line,r.col,hashes.len() as u32,r.sha256.len() as u32]);
            hashes.push_str(&r.sha256);
        }
        let answer=splice(text,&rows.iter().collect::<Vec<_>>());
        let (code,order)=match answer {
            Ok(result)=>{
                let mut order:Vec<_>=(0..rows.len()).collect();
                order.sort_by_key(|&i|std::cmp::Reverse((rows[i].line,rows[i].col)));
                let mut applied=text.to_string();
                for &i in &order {
                    let r=&rows[i];
                    let mut r=r.clone();
                    r.sha256=contract::plan_digest(applied.as_bytes());
                    applied=splice(&applied,&[&r]).unwrap();
                }
                assert_eq!(applied,result);
                (rows.len() as i64,order)
            }
            Err(e)=>{
                let code=if e.message.starts_with("the file changed"){-4}else{assert!(e.message.starts_with("two set-rows"));-5};
                let i=rows.iter().rposition(|r|r.line==e.line&&r.col==e.col).unwrap();
                (code,vec![i])
            }
        };
        writeln!(f,"{}",json!([text,hashes,places,code,order])).unwrap();
    }
    for (property,row,state,expression) in [("color","color",None,false),("color","opacity",None,false),("color","color",Some("hover"),false),("unknown","unknown",None,false),("padding","padding",None,false),("padding","padding-left",None,false),("border-color","border-top-color",None,false),("opacity","opacity",None,true)]{
        let mut a=source[0].clone();
        a.name=property.to_string();
        if expression {a.value=Expr::Ident("local".into(),a.value.span())}
        let all=text.lines().map(str::to_owned).collect::<Vec<_>>();
        let answer=check(&a,row,state,&all);
        let code=match answer {
            Ok(())=>0,
            Err(s) if s.starts_with("the attribute")=>1,
            Err(s) if s.contains("is a layout row")=>2,
            Err(s) if s.contains("is written in the shorthand")=>3,
            Err(s) if s.contains("is no style row")=>4,
            Err(s)=>{assert!(s.contains("written as an expression"));5},
        };
        let bare=|n:&str|Attr{name:n.into(),..a.clone()};
        let have=contract_lower::tags::rows(&bare(property));
        let wanted=contract_lower::tags::rows(&bare(row));
        let ids=|x:&[StyleId]|x.iter().map(|v|*v as u32).collect::<Vec<_>>();
        writeln!(f,"{}",json!([property,row,state,ids(&have),ids(&wanted),have.iter().any(|r|r.affects_layout()),plain(&a.value),code])).unwrap();
    }
}

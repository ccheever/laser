fn baselines(){
    use serde_json::json;
    let plain=json!({"modifiers":{"mode":{"contexts":{"x":[]}}}});
    let mut one=plain.clone();
    one["sets"]=json!({"exact":{"sources":[{"$extensions":{"exact":{"export":"forma-dtcg/1","digest":"one"}}}]}});
    let mut two=one.clone();two["sets"]["exact"]["sources"][0]["$extensions"]["exact"]["digest"]=json!("two");
    let other=json!({"modifiers":{"mode":{"contexts":{"y":[]}}}});
    let a=one.to_string();
    let b=two.to_string();
    let p=plain.to_string();
    let q=other.to_string();
    let empty=json!({"modifiers":{"mode":{"contexts":{}}}});
    let first=json!({"modifiers":{"mode":{"contexts":{"x":[],"y":[]}}}});
    let e=empty.to_string();
    let g=first.to_string();
    let bad="{".to_owned();
    for doc in [&plain,&one,&other,&empty,&first,&json!({})]{
        for list in [vec![&a],vec![&e],vec![&g],vec![&b],vec![&q],vec![&a,&a],vec![&b,&a],vec![&q,&b,&b],vec![&p,&a],vec![&bad,&a],vec![&a,&b,&bad],vec![&p,&p]] {
            let mut input=vec![0;4];json_wire(doc,&mut input);
            let mut x=vec![];
            let mut out=vec![];
            let mut kept=vec![];
            for &b in &list {
                let mut tape=vec![];
                match serde_json::from_str(b){
                    Ok(v)=>{word(&mut tape,0);json_wire(&v,&mut tape)}
                    Err(e)=>{word(&mut tape,1);tape.extend(e.to_string().as_bytes())}
                }
                field(&mut x,&tape);kept.push(b.clone());
            }
            let fresh=kept.pop().unwrap();
            match crate::export::sample_baseline(doc,&kept,&fresh){
                Ok(found)=>word(&mut out,1+list.iter().position(|&b|*b==found).unwrap()),
                Err(e)=>{word(&mut out,0);out.extend(e.as_bytes())}
            }
            record(7,&input,&x,&out)
        }
    }
}

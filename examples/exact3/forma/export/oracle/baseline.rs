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

fn decisions(){
    use serde_json::json;
    use crate::export as e;
    use crate::export_batch::Planned;
    let mut docs=vec![json!({})];
    for axes in [json!([]),json!([1]),json!([1.0]),json!([2]),json!([{"name":"a","values":["x"]}]),json!(null)]{
        let doc=json!({"sets":{"exact":{"sources":[{"$extensions":{"exact":{"export":"forma-dtcg/1","contexts":{"l":{"modes":{"a":"x"},"scheme":"light"},"r":{"modes":{"a":"x"},"scheme":"dark"}},"axes":axes}}}]}},"modifiers":{"mode":{"contexts":{"l":[],"r":[]}}}});
        docs.push(doc)
    }
    for a in &docs{
        for b in &docs{
            let mut x=vec![0;4];json_wire(a,&mut x);
            let mut y=vec![0;4];json_wire(b,&mut y);
            let msg=e::sample_explicit(a.clone(),b.clone()).err().unwrap_or_default();
            record(27,&x,&y,msg.as_bytes())
        }
    }
    for cells in [&[][..],&[0],&[1],&[2],&[0,1],&[0,0],&[2,1],&[2,1,0],&[1,0,0]]{
        for (found,present) in [(true,true),(true,false),(false,false)]{
            let mut out=vec![];
            match e::sample_plan(found,present,cells){
                Planned::Unchanged=>word(&mut out,1),
                Planned::Kind(..)=>word(&mut out,0),
                Planned::Report(c,why)=>{word(&mut out,2);word(&mut out,c.parse().unwrap_or(0));out.extend(why.as_bytes())},
                _=>unreachable!()
            }
            record(28,cells,&[found as u8,present as u8],&out);
        }
    }
    for order in ["","a","ab","aa","abbabba","abcdabefgh"]{
        let rows=order.bytes().enumerate().map(|(i,k)|(i.to_string(),vec![("axis".to_string(),(k as char).to_string())],i%2==0)).collect::<Vec<_>>();
        let mut s=vec![];word(&mut s,1);
        for (n,m,d) in &rows{
            field(&mut s,n.as_bytes());let mut v=vec![];word(&mut v,1+usize::from(*d));
            for (a,b) in m{field(&mut v,a.as_bytes());field(&mut v,b.as_bytes())}
            field(&mut s,&v);
        }
        let mut out=vec![];
        for (m,pair) in e::sample_tuples(rows.clone()){
            word(&mut out,rows.iter().position(|(_,other,_)|other==&m).unwrap());
            for c in pair{word(&mut out,c.parse().unwrap())}
        }
        record(29,&s,&[],&out)
    }
}

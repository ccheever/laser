#[test]
fn fe_boundary_inputs(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var_os("FE_HISTORY").unwrap()).unwrap();
    fn row(s:&str,r:&str,n:f64)->(Key,Lit){(("S".into(),s.into(),r.into()),Lit::Num(n))}
    let x=row("hover","border",1.0);
    let y=row("hover","border-left-color",2.0);
    let z=row("hover","opacity",0.0);
    let q=row("","color",2.0);
    for (a,b) in [
        (vec![],vec![]),(vec![x.clone()],vec![x.clone()]),(vec![q.clone()],vec![]),
        (vec![],vec![x.clone(),y.clone(),x.clone()]),
        (vec![x.clone(),y.clone(),z.clone()],vec![y.clone(),x.clone(),q.clone()]),
        (vec![x.clone(),y.clone()],vec![y.clone(),row("hover","border",3.0)]),
        (vec![z.clone()],vec![row("hover","opacity",-0.0)]),
        (vec![z.clone()],vec![row("hover","opacity",1.0)]),
        (vec![row("hover","opacity",1.0)],vec![z.clone()]),
        (vec![row("hover","opacity",-0.0)],vec![row("hover","opacity",1.0)]),
        (vec![row("hover","opacity",1.0)],vec![row("hover","opacity",-0.0)]),
        (vec![x.clone(),y.clone(),z.clone()],vec![z.clone(),x.clone(),y.clone()]),
        (vec![x.clone(),x.clone(),y.clone()],vec![y.clone(),x.clone()]),
        (vec![x.clone()],vec![(x.0.clone(),Lit::Str("1".into()))]),
        (vec![row("","border",0.0),row("","border-left",1.0)],vec![row("","border-left",1.0),row("","border",0.0)])
    ]{
        let (data,rows)=history_rows(&a,&b);
        let mut expected=Vec::new();
        for e in state_edits(&a,&b){
            expected.push(e.order as u8);
            if e.order {
                let j=a.iter().position(|((s,t,r),_)|*s==e.key.0 && *t==e.key.1 && border(r)).unwrap();
                expected.extend((j as u32).to_le_bytes());
                for l in [e.before,e.after]{crate::fe_packet::put(&mut expected,&l.unwrap().text());}
            }else{
                for (side,start) in [(&a,0),(&b,a.len())] {
                    let pos=side.iter().position(|(k,_)|k==&e.key).map_or(u32::MAX,|i|(start+i) as u32);
                    expected.extend(pos.to_le_bytes());
                }
            }
        }
        writeln!(f,"{}",json!([data,rows,a.len(),expected])).unwrap();
    }
}

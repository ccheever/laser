fn batches(){
    use crate::{Op,Vocab,Diagnostic};
    let base="forma t\n\ndials\n  c: color = #000000\n  n: number = 0.2  in 0..1\n\naxes\n  variant = x | y\n\ntheme\n  a = c\n    when variant=y: #111111\n  b = #222222\n  other = #333333\n";
    let design=crate::parse(base).unwrap();
    let packet=crate::samples::projection::design(&design,&Vocab::default());
    let mut members=vec![];
    let mut ops=vec![];
    for (i,name) in ["a","b","c","a","t","n"].iter().enumerate(){
        let op=if *name=="c" || *name=="n"{Op::SetDial{name:name.to_string(),value:"red".into()}}else{
            Op::SetToken{name:name.to_string(),value:"red".into(),when:vec![],at:None,comment:None}
        };
        members.push(vec![op]);word(&mut ops,i+1);field(&mut ops,name.as_bytes())
    }
    let refs:Vec<_>=members.iter().enumerate().map(|(i,m)|(i,m.as_slice())).collect();
    for lines in [&[][..],&[1],&[4],&[5],&[9],&[10],&[11],&[12],&[13],&[14],&[4,10,11,12],&[12,10,11],&[10,6]]{
        let mut x=vec![];field(&mut x,&ops);
        let all=lines.iter().map(|&l|{u(&mut x,l);Diagnostic::new("test","",l,1)}).collect::<Vec<_>>();
        let mut out=vec![];
        if let Some(by)=crate::export_batch::blamed(base,&all,&refs){
            for &l in lines{
                word(&mut out,1+by.iter().find(|(_,ds)|ds.iter().any(|d|d.line==l)).unwrap().0)
            }
        }
        record(14,&packet,&x,&out)
    }
    for (base,edits) in [
        ("forma t\n\ntheme\n  a = #000000\n  b = 4px\n",vec![("a","light-dark(b, #000000)"),("b","#ff0000")]),
        ("forma t\n\ntheme\n  a = #000000\n  b = #ff0000\n",vec![("a","light-dark(b, #000000)"),("b","4px")]),
        ("forma t\n\ntheme\n  a = #000000\n  b = #ff0000\n",vec![("a","red"),("bad","4px"),("b","blue")]),
    ]{
        let m:Vec<_>=edits.iter().map(|&(name,value)|[Op::SetToken{name:name.into(),value:value.into(),when:vec![],at:None,comment:None}]).collect();
        let input:Vec<_>=m.iter().map(|a|a.as_slice()).collect();
        for limit in [0,base.len()-1,base.len(),10000]{
            let mut trace=vec![];
            crate::export_batch::TRACE.with(|t|t.borrow_mut().clear());
            let (result,used)=crate::budget::measured(limit as u64,||crate::export_batch::judged(base,&input,&Vocab::default()).unwrap());
            word(&mut trace,m.len());word(&mut trace,limit);
            let mut out=vec![];
            crate::export_batch::TRACE.with(|t|{
                for (cost,members,answer) in t.borrow().iter(){
                    word(&mut trace,*cost);
                    word(&mut trace,answer.len());
                    for &b in answer{word(&mut trace,b)}
                    word(&mut out,members.len());
                    for &k in members{word(&mut out,k)}
                }
            });
            word(&mut out,0);
            word(&mut out,used as usize);
            for (k,_) in result.refused{word(&mut out,k)}
            record(15,&trace,&[],&out)
        }
    }
}

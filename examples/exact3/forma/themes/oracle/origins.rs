// Observe the same tokens first at landing and then at settlement.
// Vary the boundary between typed and colour groups independently.
fn origin_cases(){
    use import::{landing, Mapped, Unmapped};
    let d=crate::parse("forma t\n\ntheme\n  ink: number = 3\n").unwrap();
    let vocab=Vocab::default();
    let mapped=|name:&str,value:&str|Mapped{name:name.into(),value:value.into(),kind:None,whens:vec![]};
    let source=|block:&str,key:&str,token:Option<String>|Unmapped{
        block:block.into(),name:key.into(),token,value:"♢".into(),why:"before".into()
    };
    let entries:Vec<(String,Vec<Unmapped>)>=vec![
        ("ink".into(),vec![source("dark","--a",Some("old".into())),source("(derived)","--b",None)]),
        ("other".into(),vec![]),
        ("a".into(),vec![source("light","--pass",None)]),
        ("ink".into(),vec![source("","--x",None)]),
        ("b".into(),vec![source("root","--c",Some("b".into()))]),
    ];
    let choices=[mapped("a","#fff"),mapped("ink","#000"),mapped("b","missing")];
    let mut moved_total=0;
    for order in [vec![0,1,2],vec![1,0,2]]{
    let choices=order.into_iter().map(|i|choices[i].clone()).collect::<Vec<_>>();
    for n in 0..=choices.len(){
        let before=&choices[..n];
        let reasons=landing::landing(before,&[],&[],&d,&vocab).unwrap();
        for split in 0..=entries.len(){
            let mut b=vec![];let mut q=vec![];
            for rows in [&entries[..split],&entries[split..]]{
                if rows.is_empty()&&!b.is_empty(){continue}
                u(&mut b,rows.len() as u32);
                for (name,group) in rows{
                    string(&mut b,name);u(&mut b,group.len() as u32);
                    for item in group{record_report(&mut b,item)}
                }
            }
            u(&mut q,n as u32);
            for (t,r) in before.iter().zip(&reasons){
                string(&mut q,&t.name);opt_text(&mut q,r.as_deref())
            }
            let mut tokens=before.to_vec();let mut refused=vec![];
            let moved=landing::settle(&mut tokens,&entries,(&[],&[]),&d,&vocab,&mut refused).unwrap();
            moved_total+=moved;
            let mut out=vec![];
            u(&mut out,moved as u32);u(&mut out,tokens.len() as u32);
            for t in tokens{u(&mut out,before.iter().position(|x|x==&t).unwrap() as u32)}
            for r in &refused{record_report(&mut out,r)}
            row(42,&b,&q,&out)
        }
    }
    }
    assert!(moved_total>0)
}

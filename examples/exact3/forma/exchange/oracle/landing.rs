thread_local!{
    static FOLDS:std::cell::RefCell<Vec<(u8,Design,Vec<u8>)>>=Default::default();
}
pub(crate) fn observe(stage:u8,d:Design,v:&Vocab)->Result<Folding,Vec<Diagnostic>>{
    let result=crate::check_design(d.clone(),v);
    FOLDS.with(|xs|xs.borrow_mut().push((stage,d,xwire::reply(&result))));
    result
}
fn portion(b:&mut Vec<u8>,s:&[u8]){u(b,s.len() as u32);b.extend(s)}
fn projections(d:&Design,ts:&[import::Mapped],axes:&[(String,Vec<String>)],actual:&Design)->Vec<u8>{
    let mut b=vec![];
    for (i,(key,values)) in axes.iter().enumerate(){
        let j=actual.axes.iter().position(|a|&a.name.value==key).unwrap();
        let a=&actual.axes[j];
        if j>=d.axes.len(){
            assert_eq!(&a.values,values);
            for v in [1,i as u32,a.name.line,a.name.col]{u(&mut b,v)}
        }else{
            for v in &a.values[d.axes[j].values.len()..]{
                for x in [2,j as u32,i as u32,values.iter().position(|z|v==z).unwrap() as u32]{u(&mut b,x)}
            }
        }
    }
    for (i,t) in ts.iter().enumerate(){
        let line=10_000_000+i as u32;
        let Some((j,row))=actual.tokens.iter().enumerate().find(|(_,a)|a.name.line==line) else{continue};
        assert_eq!(row.value.value,t.value);
        assert_eq!(row.name.value,t.name);
        if j>=d.tokens.len(){
            for v in [3,i as u32,row.name.line,row.value.col]{u(&mut b,v)}
            continue
        }
        for v in [4,i as u32,row.name.line,j as u32,row.whens.len() as u32]{u(&mut b,v)}
        for w in &row.whens{
            if w.line>=10_000_000{
                let id=(w.line-10_000_000) as usize;
                u(&mut b,1+id as u32);
                u(&mut b,ts[id].whens.iter().position(|(c,v)|*c==w.conds&&*v==w.value.value).unwrap() as u32)
            }else{
                u(&mut b,0);
                u(&mut b,d.tokens[j].whens.iter().position(|v|v==w).unwrap() as u32)
            }
        }
    }
    b
}
fn landing_case(d:&Design,ts:&[import::Mapped],axes:&[(String,Vec<String>)],owned:&[&str],limit:u32)->u32{
    let s=validations(d,ts,axes,owned,false);
    FOLDS.with(|xs|xs.borrow_mut().clear());
    let (answer,used)=crate::budget::measured(limit as u64,||import::landing::landing(ts,axes,owned,d,&Vocab::default()));
    let calls=FOLDS.with(|xs|std::mem::take(&mut *xs.borrow_mut()));
    let mut x=vec![];let mut want=vec![];
    u(&mut x,limit);u(&mut want,used as u32);
    for (stage,probe,q) in &calls{
        x.push(*stage);
        match stage{
            0=>{
                for t in &d.tokens{x.push((!probe.tokens.contains(t)) as u8)}
                for a in &d.dials{x.push((!probe.dials.contains(a)) as u8)}
            }
            1=>assert_eq!(probe,d),
            _=>portion(&mut x,&projections(d,ts,axes,probe)),
        }
        portion(&mut x,q)
    }
    match answer{
        Ok(why)=>{u(&mut want,0);for w in why{opt(&mut want,&w)}}
        Err(e) if e.id=="forma-import-source"=>u(&mut want,1),
        Err(e) if e.id=="forma-import-axis"=>{u(&mut want,2);want.extend(e.message.as_bytes())}
        Err(e)=>{u(&mut want,3);want.extend(diag(&e))}
    }
    row(29,&s,&x,&want);
    used as u32
}
fn settlements(d:&Design,input:&[import::Mapped]){
    let mut ts=input.to_vec();
    let mut src=vec![];
    for (i,name) in ["t.gap","absent","t.radius","t.alias","t.gap","t.new"].iter().enumerate(){
        let entries=["root","(derived)","dark"].iter().enumerate().map(|(j,block)|import::Unmapped{
            name:format!("{i}.{j}"),token:None,block:block.to_string(),value:"1".into(),why:"".into()
        }).collect();
        src.push((name.to_string(),entries))
    }
    let mut out=vec![];
    let moved=import::landing::settle(&mut ts,&src,(&[],&[]),d,&Vocab::default(),&mut out).unwrap();
    let mut mask=vec![];let mut want=vec![];
    u(&mut want,moved as u32);
    let mut seen=0;
    for (i,t) in input.iter().enumerate(){
        let kept=ts.contains(t);
        mask.push(!kept as u8);
        if kept{u(&mut want,i as u32);u(&mut want,u32::MAX)}
        while seen<out.len()&&out[seen].token.as_ref()==Some(&t.name){
            let (a,b)=out[seen].name.split_once('.').unwrap();
            u(&mut want,i as u32);u(&mut want,a.parse().unwrap());u(&mut want,b.parse().unwrap());
            seen+=1
        }
    }
    assert_eq!(seen,out.len());
    row(30,&xwire::sources(input,&src),&mask,&want)
}

fn landing_cases(){
    let lim=1_000_000;
    let len=Some("length");
    let base=crate::parse("forma app\n\ntheme\n  t.radius: length = 4px\n  bridge: length = t.radius\n  derived: length = calc(bridge + 1px)\n  t.gap: length = 8px\n  t.b: length = 1px\n  both: length = calc(t.radius + t.b)\n").unwrap();
    let ts=vec![
        proposal("t.radius",len,"1rem"),proposal("t.gap",None,"#ffffff"),
        proposal("t.new",Some("length"),"2px"),proposal("t.alias",None,"t.gap"),proposal("t.b",len,"2px")
    ];
    let used=landing_case(&base,&ts,&[],&[],lim);
    for limit in [0,1,used/3,used/2,used-1,used,used+1]{landing_case(&base,&ts,&[],&[],limit);}
    settlements(&base,&ts);
    let empty=crate::parse("forma t\n").unwrap();
    landing_case(&empty,&[],&[],&[],lim);
    for name in ["bad key","invalid..name","x","red"]{
        let a=[proposal(name,len,"4px"),proposal("b",len,"x"),proposal("c",len,"b"),proposal("font",Some("family"),"'x b c'")];
        landing_case(&empty,&a,&[],&[],lim);
    }
    for value in ["1px","2rem","bad","3","1px # comment","calc(30px + 2rem)","t"]{
        let a=[proposal("t",len,value),proposal("v",len,"t"),proposal("u",len,"v")];
        landing_case(&empty,&a,&[],&[],lim);
    }
    for key in ["brand","notice","dark-style","bad key"]{
        let axes=[(key.to_string(),vec!["one".into(),"two".into()])];
        landing_case(&base,&ts[2..3],&axes,&[],lim);
    }
    let d=crate::parse("forma app\n\ndials\n  brand: color = #ffffff\n\ntheme\n  t.ink = brand\n").unwrap();
    landing_case(&d,&[proposal("t.ink",None,"#000000")],&[],&[],lim);
    let d=crate::parse("forma app\n\naxes\n  theme = default | ocean\n\ntheme\n  s.primary: length = 1rem\n    when theme=default: 4px\n    when theme=ocean: 8px\n  derived: length = calc(s.primary + 1px)\n").unwrap();
    let branches=crate::parse("forma app\n\naxes\n  theme = default | ocean\n\ntheme\n  accent = #eeeeee\n  other = #aaaaaa\n  ink: color = #ffffff\n    when theme=ocean: accent\n    when theme=default: other\n").unwrap();
    for value in ["#112233","1px","2"]{
        landing_case(&branches,&[proposal("accent",None,value),proposal("other",None,"#445566")],&[],&[],lim);
    }
    let mut t=proposal("s.primary",len,"1rem");
    for _ in 0..2{
        for owned in [&[][..],&["theme"][..]]{
            landing_case(&d,&[t.clone()],&[],owned,lim);
            landing_case(&d,&[t.clone()],&[("theme".into(),vec!["ocean".into(),"fall".into(),"fall".into()])],owned,lim);
        }
        t.whens.push((vec![("theme".into(),"ocean".into())],"8px".into()));
        t.whens.push((vec![("theme".into(),"fall".into())],"6px".into()))
    }
    let d=crate::parse("forma app\n\naxes\n  dark-style = black | dim  under scheme=dark\n\ntheme\n  t.brand = #ffffff\n    when dark-style=dim: light-dark(#ffffff, #222222)\n").unwrap();
    landing_case(&d,&[proposal("t.brand",None,"#000000")],&[],&[],lim);
    let d=crate::parse("forma t\n\ntheme\n  a: length = 1px\n  b: number = missing\n  c: number = b\n").unwrap();
    landing_case(&d,&[proposal("a",None,"red"),proposal("b",len,"1px"),proposal("other",len,"14px")],&[],&[],lim);
}

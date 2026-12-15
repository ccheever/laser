pub(crate) fn substitute(data:&[u8],tests:&[String],token:impl Fn(&str)->Option<String>){
    let mut x=vec![];let mut b=vec![];
    for key in tests{
        string(&mut x,key);
        if let Some(value)=token(key){u(&mut b,1);string(&mut b,&value)}else{u(&mut b,0)}
    }
    row(38,data,&x,&b)
}

pub(crate) fn composed(data:Vec<u8>,items:&[twire::Other],actions:&[twire::Action],expanded:&[Result<String,String>],made:&[import::Mapped],errors:&[import::Unmapped])->(Vec<u8>,Vec<usize>){
    let mut commands=vec![];let mut jobs=vec![];
    for (keys,reason) in actions{
        if let Some(why)=reason{u(&mut commands,keys[0].0 as u32+1);string(&mut commands,why)}
        else{
            u(&mut commands,0);u(&mut commands,keys.len() as u32);
            for &(i,op,_) in keys{
                u(&mut commands,i as u32);u(&mut commands,op);
                if op>=2{u(&mut jobs,i as u32)}
            }
        }
    }
    row(37,&data,&[],&commands);
    let mut b=vec![];
    for reply in expanded{
        u(&mut b,reply.is_err() as u32);string(&mut b,match reply{Ok(x)|Err(x)=>x})
    }
    row(39,&data,&jobs,&b);
    let s=twire::completed(data,items,actions);
    let mut names=made.iter();let mut reports=errors.iter();let mut keep=vec![];let mut output=vec![];
    for (i,(keys,why)) in actions.iter().enumerate(){
        if why.is_some()||keys.iter().any(|(_,_,x)|x.is_err()){
            u(&mut output,0);u(&mut output,keys.len() as u32);
            for _ in keys{record_report(&mut output,reports.next().unwrap())}
        }else{
            let t=names.next().unwrap();keep.push(i);
            u(&mut output,i as u32+1);string(&mut output,&t.name);
            string(&mut output,t.kind.unwrap());string(&mut output,&t.value)
        }
    }
    assert!(names.next().is_none()&&reports.next().is_none());
    row(40,&s,&[],&output);
    (s,keep)
}

fn written_cases(){
    use import::{tailwind as t,forma_name,Mapped};
    let d=crate::parse("forma t\n").unwrap();
    let vocab=Vocab::default();
    let mut tests=vec!["--missing".to_string(),"--color-x".into(),"--color-y".into(),"--text-z".into()];
    let colours=vec![("--color-x".to_owned(),"a.x".to_owned()),("--color-y".into(),"a.y".into())];
    let map=colours.iter().cloned().collect();
    let mut run=|cases:&[(String,String)],stage:usize|{
        let mut items=vec![];let mut src=vec![];
        for (key,value) in cases{
            let t::Kind::Other(k,parts)=t::kind(key)else{panic!("{key}")};
            let token=forma_name("a",&parts.iter().map(String::as_str).collect::<Vec<_>>());
            items.push((key.clone(),value.clone(),token.clone(),k.into(),"@theme".into(),import::kinds::vars_in(value)));
            src.push(t::test_other(key,value,&token,k));
        }
        let changed:Vec<(String,String)>=match stage{
            1=>vec![("--leading-snug".into(),".dark".into()),("--leading-snug".into(),":root".into())],
            2=>vec![("--text-x--line-height".into(),":root".into())],
            3=>vec![("--absent".into(),".o".into())],
            _=>vec![]
        };
        let shadow:Vec<String>=match stage{2|4=>vec!["--a".into(),"--leading-snug".into()],_=>vec![]};
        let shadowed=shadow.iter().cloned().collect();
        let mut made=vec!["a.x".to_string()];
        if stage==5{made.push("a.type.x".into())}
        let mut tokens=made.iter().map(|name|Mapped{name:name.clone(),kind:None,value:"#abc".into(),whens:vec![]}).collect::<Vec<_>>();
        let data=twire::others(&items,&changed,&shadow,&colours,&made);
        tests.truncate(4);
        for item in &items{tests.push(item.0.clone())}
        t::exercise(data,&items,&tests,&src,&map,(&changed,&shadowed),(&d,&vocab),(&mut tokens,&mut vec![],&mut vec![]));
    };
    let cases=[("--text-x--font-weight","700"),("--leading-snug","1.2"),("--text-x","12px"),
        ("--text-x--line-height","var(--leading-snug)"),("--text-x--other","x"),("--font-size-x","1em"),
        ("--text-y","var(--text-x)"),("--text-y--line-height","calc(1 + 1)"),
        ("--text-z--line-height","2"),("--spacing-x","var(--missing)"),("--spacing-x--test","2"),
        ("--font-x","'a  b'"),("--shadow-z","0 1px 2px var(--color-x)"),
        ("--inset-shadow-s","inset 1px 2px 3px red"),("--text-a","var(--absent)"),
        ("--text-c","var(--text-a)"),("--text-d","var(--text-z)"),("--text-e","var(--leading-snug) var(--leading-snug)"),
        ("--text-f","var(--z,2px)"),("--text-g","var(--a"),("--text-h","var(--color-x)"),
        ("--text-j","var(--text-j)"),("--text-p--line-height","var(--none)"),("--text-p","1rem"),
        ("--text-p--font-weight","var(--bad)"),("--text-v","1px"),("--text-v--line-height","var(--bad)"),
        ("--text-double","var(--text-x) var(--text-x)"),("--text-k","var(--text-a)"),("--text-l","var(--x) var(--a)")];
    let cases=cases.iter().map(|(k,v)|(k.to_string(),v.to_string())).collect::<Vec<_>>();
    for n in [0,1,3,4,8,12,16,21,26,30]{run(&cases[..n],0)}
    for stage in 1..6{run(&cases,stage)}
    let chain=(0..19).map(|i|(format!("--text-t{i}"),if i==18{"1em".into()}else{format!("var(--text-t{})",i+1)})).collect::<Vec<_>>();
    run(&chain,0);
    for x in ["","1","1.2","x(","()"," a","1/2","a\u{2003}b","a\tb","a)"]{
        row(41,x.as_bytes(),&[],&[(x.contains(char::is_whitespace)||x.contains('(')) as u8])
    }
}

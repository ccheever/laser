fn shade(){
    use import::shadcn;
    for (name,side) in [("a",false),("b",true),("",false),("default",false),("ocean",false)]{
        for width in [0,1,2,3,16,21,22,32,64,65,66,67]{
            let mut d=Design::default();
            let at=|v:&str|At{value:v.into(),line:1,col:1};
            if width!=0{
                d.axes.push(syntax::Axis{name:at("layout"),values:(0..width).map(|i|format!("v{i}")).collect(),under_dark:false});
                if width>=66{d.axes.push(syntax::Axis{name:at("theme"),values:vec!["default".into(),"a".into()],under_dark:false})}
                if width%2==0{d.axes.push(syntax::Axis{name:at("theme"),values:vec!["ocean".into(),"a".into()],under_dark:false})}
            }
            let mut targets=vec![(None,false)];
            if !name.is_empty() && name!="default"{targets.push((Some(name.to_owned()),side))}
            let mut decls=vec![("".into(),"--a".into(),"1".into(),targets.clone())];
            if width>1 && !name.is_empty(){targets.push((Some("new".into()),true))}
            decls.push(("".into(),"--b".into(),"2".into(),targets));
            let s=xwire::declarations(&decls,None,&[],&[]);
            let design=xwire::design(&d,&Vocab::default());
            let mut b=vec![];
            match shadcn::axis(decls,&d){
                Ok(themes)=>{
                    u(&mut b,0);for t in &themes{string(&mut b,t)}
                    let axes=shadcn::packed_axis(&themes);
                    let mut packed=vec![];string(&mut packed,"theme");
                    u(&mut packed,axes.len() as u32);
                    for (axis,values) in axes{
                        assert_eq!(axis,"theme");
                        u(&mut packed,values.len() as u32);
                        for name in values{string(&mut packed,&name)}
                    }
                    row(46,&b[4..],&[],&packed)
                }
                Err(ds)=>{u(&mut b,1);b.extend(diag(&ds[0]))}
            }
            row(19,&s,&design,&b)
        }
    }
    for (s,tail,dark,has) in [
        (vec![],true,false,true),(vec![],true,true,false),(vec!["html"],true,true,true),
        (vec![":root"],false,false,true),(vec![":root"],true,false,true),(vec![".dark"],true,false,true),(vec![".theme-d"],true,true,true),
        (vec![".theme-a",":root",".bad"],false,true,true),(vec![".dark"],false,false,true),(vec![],false,false,false)]{
        let parts=s.iter().map(|t|t.to_string()).collect::<Vec<_>>();
        let mut data=vec![];for p in &parts{string(&mut data,p)}
        let mut b=vec![];
        if tail{
            match import::tailwind::probe_rules(&parts,has){
                Ok(d)=>{u(&mut b,0);u(&mut b,if d||dark{4}else{0})}
                Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}
            }
        }else{
            match shadcn::targets(&parts,dark){
                Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}
                Ok(ts)=>{u(&mut b,0);for (name,side) in ts{u(&mut b,side as u32);string(&mut b,&name.unwrap_or_default())}}
            }
        }
        row(20,&data,&[tail as u8,dark as u8,has as u8],&b)
    }
    for v in ["0   0% 100%","  120\t45%  12% ","hsl(0)","'a  b'","", "thing", "a(b", "😄  \u{2003} red"]{
        row(21,v.as_bytes(),&[],shadcn::hsl(v).unwrap_or_default().as_bytes())
    }
    let props=[("--x","var(--z)"),("--y","var(--x)"),("--z","4px"),("--font-s","var(--h)"),
        ("--shadow","var(--font-s)"),("--h","x"),("--shadow-test","var(--shadow-test)"),("--font-x","0"),
        ("--a","var(--b)"),("--b","var(--c)"),("--c","var(--a)"),("--d","var(--u)"),("--u","0"),("--u","no"),
        ("--font-a","hi"),("--shadow-x","hi"),("--font-z","var(--missing)"),("--x","var(--x)"),("--font-c","var(--h2)"),("--h2","var(--h3)"),("--h3","var(--h2)"),("--font-e","var(--end)"),("--end","var(--missing)")];
    let decls=props.iter().map(|(a,b)|("".into(),a.to_string(),b.to_string(),vec![])).collect::<Vec<_>>();
    for n in 0..=decls.len(){
        let s=xwire::declarations(&decls[..n],None,&[],&[]);
        let tags=shadcn::other(&decls[..n]).into_iter().map(|k|match k{
            None=>0,Some("length")=>1,Some("box-shadow")=>2,Some("family")=>3,_=>unreachable!()
        }).collect::<Vec<_>>();
        row(22,&s,&[],&tags)
    }
}

fn chain(){
    for n in [255,256,257]{
        let key=|i|if i==0{"--font-a".to_owned()}else{format!("--z{i}")};
        let decls=(0..n).map(|i|("".into(),key(i),format!("var({})",key(i+1)),vec![])).collect::<Vec<import::engine::Decl>>();
        let data=xwire::declarations(&decls,None,&[],&[]);
        let kind=import::shadcn::other(&decls)[0];
        row(28,&data,&[],&[match kind{None=>0,Some("family")=>3,_=>unreachable!()}]);
    }
}

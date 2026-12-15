fn axes_cases(){
    let at=|line:u32,x:&str|At{value:x.to_owned(),line,col:line+7};
    let axis=|line:u32,name:&str,values:&str,under:bool|Axis{name:at(line,name),values:values.split_whitespace().map(String::from).collect(),under_dark:under};
    let token=|whens:&[&str]|Token{name:at(19,"bg"),kind:None,meta:vec![],value:at(19,"red"),
        whens:whens.iter().enumerate().map(|(j,w)|When{
            conds:w.split_whitespace().map(|s|s.split_once('=').unwrap()).map(|(k,v)|(k.into(),v.into())).collect(),
            value:at(20+j as u32,"blue"),line:99+j as u32,col:4+j as u32}).collect()};
    let mut design=Design::default();
    let mut run=|d:&Design|{
        let (mut out,errors)=check::axis_probe(d,&Vocab::default());
        for e in errors{diagnostic(&mut out,&e)}
        row(5,&check_wire::design(d,&Vocab::default()),&[],&out)
    };
    run(&design);
    design.tokens=vec![token(&[]),token(&["a=x","a=y","b=y","a=x b=y","b=y a=x","a=y b=z","c=x","a=x a=y","b=w b=w","a=w a=x","a=y a=x a=y","b=x a=y"])];
    run(&design);
    design.axes=vec![axis(1,"b","x y z",true),axis(2,"a","x y",false)];
    run(&design);
    design.axes.push(axis(3,"b","x y y",false));run(&design);
    design.axes=vec![axis(4,"a","x y",false),axis(5,"b","x y",false)];
    design.tokens=vec![token(&["a=x","b=x","a=x b=x","a=y","b=y","b=y","b=x","b=x"])];
    run(&design);
    design.axes=vec![axis(1,"scheme","abc xyz",false),axis(2,"contrast","c c",true),axis(3,"color-scheme","x",false)];
    run(&design);
    design.tokens.clear();
    design.axes=vec![axis(3,"Scheme","x",false),axis(4,"Contrast","dark light",false)];run(&design);
    for n in [1,63,64,65,66]{
        let values=(0..n).map(|i|format!("v{i}")).collect();
        design.axes=vec![Axis{name:at(4,"length"),values,under_dark:false}];
        run(&design)
    }
    for n in [2,4,5,16,32]{
        design.axes=(0..n).map(|i|axis(4+i,&format!("a{i}"),"a b c d",i==1)).collect();
        run(&design)
    }
}

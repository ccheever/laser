fn scopes(){
    use import::{shadcn as s,tailwind as t};
    let words=[""," ",":root","html","body",".light",".dark",".theme-a",".theme-a.dark",".theme-a.dark.theme-b",
        ".theme-default",".theme-",".theme-1",".theme-2a","[data-theme='default']","[data-theme=dark]","[data-theme=\"x\"]",
        "[data-theme='blue-red']","[data-theme=\"'nav'\"]",".theme-foo:root .dark","*","x","[data-theme=",".card .theme-a",
        "html:root[foo]",".DARK","b.odd","  bad  ","  .dark   ","[data-theme=]","[data-theme='']","🦭","'.light'",":root.dark","body.light","[data-theme=a]x","html\u{85}.dark"];
    for i in 0..words.len(){
        for dark in [false,true]{
            for size in 0..4{
                let inputs=(0..size).map(|j|words[if j==0{i}else if j==1{i*3%words.len()}else{i}].to_owned()).collect::<Vec<_>>();
                let mut x=vec![];
                for item in &inputs{string(&mut x,item)}
                let mut b=vec![];
                match s::targets(&inputs,dark){
                    Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}
                    Ok(ts)=>{u(&mut b,0);for (name,side) in ts{u(&mut b,side as u32);string(&mut b,&name.unwrap_or_default())}}
                }
                row(4,&x,&[dark as u8],&b)
            }
        }
        let mut b=vec![];
        match t::block_of(words[i]){
            Ok(d)=>u(&mut b,if d{2}else{0}),
            Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}
        }
        row(5,words[i].as_bytes(),&[],&b)
    }
    for group in [vec![],vec![""],vec![":root"],vec![".dark"],vec!["html",".light"],vec![".dark","html"],vec!["html",".dark","err"],vec![".dark","[data-theme=dark]"],vec![" .dark ",".other"]]{
        let mut packed=vec![];for s in &group{string(&mut packed,s)}
        let mut b=vec![];
        match t::probe(&group.iter().map(|s|s.to_string()).collect::<Vec<_>>()){
            Ok(d)=>u(&mut b,if d{2}else{0}),
            Err(e)=>{u(&mut b,1);b.extend(e.as_bytes())}
        }
        row(11,&packed,&[],&b)
    }
    for arg in ["(&:where(.dark,.dark *))","(&:IS(.dark *))","(&:where(.dark *))","(&:is(.dark,.dark*))",
        "(&:where([data-theme='dark'], [data-theme=\"dark\"] *))","(&:is([data-theme=dark]*))","(&:where([data-theme=dark]*))",
        "(@media(prefers-color-scheme: dark))","(unknown)","{.foo{a}} ","   (x (y) end ","",";","()"," (🐱) ;@custom-variant dark (last) z"]{
        for head in ["@custom-variant dark","@CUSTOM-VARIANT /**/DaRk ","@custom-variant dark-","@custom-variant dark_","@custom-variant dark3","@custom-variant lite","@custom-variant light","@custom-variant dark (before);@custom-variant dark"]{
            let text=format!("{head}{arg}");
            row(6,import::strip_comments(&text).as_bytes(),&[],t::custom_variant(&text).unwrap_or_default().as_bytes())
        }
    }
    for ns in ["--font","--inset","--text","--grid-column","--grid-row","--xy","--color","-"]{
        for word in ["","-","-start","-end","-weight","-size","-color","-decoration-color","-decoration-thickness","-indent","-shadow","-ring","-underline-offset","-other"]{
            for (key,tail) in [(ns,"-*"),(ns,""),("--a","-*")]{
                let reset=format!("{key}{tail}");let var=format!("{ns}{word}");
                row(7,reset.as_bytes(),var.as_bytes(),&[t::resets(&reset,&var) as u8])
            }
        }
    }
    for (key,word) in [("--f-*","--font-size"),("--i-*","--inset-ring"),("--t-*","--text-color"),("--grid-*","--grid-row-end"),("--grid-*","--grid-column-start")]{
        row(7,key.as_bytes(),word.as_bytes(),&[t::resets(key,word) as u8])
    }
    for num in ["0"," -0","+0.0","1","1e-400","-.2 ","NaN","-inf","Infinity","1.2e3","px","x","","(1)","calc(","calc(1)","CALC("]{
        for unit in ["","px","em","rem","%","pt","PX"]{
            let v=format!(" {num}{unit}\u{85}");
            row(8,v.as_bytes(),&[],&[s::looks_like_length(&v) as u8])
        }
    }
}

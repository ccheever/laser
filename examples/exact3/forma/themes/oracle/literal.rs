fn literal_cases(){
    let mut cases=vec!["","#fff","red","rgb(255 0 0)"," currentColor ","0 0% 100%",
        "223.2 94% 40%", "   31\t 2%   4%\n", "hsl(bad)", "12",
        "0 0 1 / none", "1 2 3)", "none", "var(--brand)", "hsl(none 5% 10%)",
        "oklch(0.61 0.14 254)", "1(2 3 4", "unknown", "9\u{2003}4%\t90%"];
    cases.extend(["#rrggbb","  0 0 0 ", "HSL(0 100% 50%)","red\nred"]);
    for v in cases{
        let mut asked=Vec::new();
        let got=import::shadcn::literal_scan(v,|key|{
            let value=import::colour_literal(key);
            string(&mut asked,key);
            asked.push(value.is_some() as u8);
            string(&mut asked,value.as_deref().unwrap_or_default());
            value
        });
        let mut answer=vec![];
        if let Some(t)=got{answer.push(4);answer.extend(t.as_bytes())}
        row(44,v.as_bytes(),&asked,&answer)
    }
}

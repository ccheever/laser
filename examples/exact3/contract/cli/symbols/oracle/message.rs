fn message(trials:u32){
    let mut checked=0;
    for i in 0..trials {
        let name=format!("text{}☃",i.wrapping_mul(111013));
        let raw=match (i/4)%6 {
            0=>String::new(),1=>format!("x `{name}`"),
            2=>format!("; did you mean `{name}`?"),3=>format!("foo`{name}"),
            4=>format!("\n{name}; did you mean `other`?; did you mean `old`?"),
            _=>format!("\0{name}``"),
        };
        let op=i%4;
        let extra=if op==3 || i&4==0 {Some(name.as_str())} else {None};
        let p=message_packet(op,&raw,extra).finish();
        let answer=match op{
            0=>raw.split('`').nth(1).unwrap_or("").to_owned(),
            1=>{
                let mut text=raw;
                if let Some(at)=text.find("; did you mean `"){text.truncate(at)}
                if let Some(candidate)=extra {text.push_str(&format!("; did you mean `{candidate}`?"));}
                text
            },
            2=>format!("the unknown action `{raw}` is supplied here"),
            _=>format!("the {} `{}` is declared here",raw,extra.unwrap()),
        };
        compare(cli_k::cli_symbol_message,&p,answer.as_bytes());
        if i<24 {println!("{}",serde_json::json!(["symbol_message",p,answer]));}
        checked+=1;
    }
    eprintln!("symbol_message {checked}");
}

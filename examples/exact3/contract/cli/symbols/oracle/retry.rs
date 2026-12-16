fn retry(trials:u32){
    use contract_types::TypeError;
    let mut total=0;
    for i in 0..trials {
        let n=i.wrapping_mul(0x1735741);
        let candidate=i%5!=0;
        let routes=i%2==0;
        let text=format!("missing: π {n}");
        let error=TypeError{id:"decl",message:text.clone(),span:contract_syntax::Span::at(n,0,0,2)};
        let again=(candidate && i%7!=0).then(||TypeError{
            id:if i%9==0 {"type"} else {"decl"},
            message:if i%9==1 {"".into()}else{text},
            span:contract_syntax::Span::at(n+(i%9==2) as u32,(i%9==3) as u32,(i%9==4) as u32,2+(i%9==5) as u32),
        });
        let p=retry_packet(candidate,routes,&error,again.as_ref()).finish();
        let same=again.is_some_and(|e| (e.id,e.span,&e.message)==(error.id,error.span,&error.message));
        let response=if candidate && !same {"K"} else if routes {"R"}else{"S"};
        compare(cli_k::cli_symbol_retry,&p,response.as_bytes());
        if i<40 {println!("{}",serde_json::json!(["symbol_retry",p,response]));}
        total+=1;
    }
    eprintln!("symbol_retry {total}");
}

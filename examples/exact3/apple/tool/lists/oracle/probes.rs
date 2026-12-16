fn probes() {
    for line in ["", "Test Case", "noise Test Case 'a'", "Executed", "Executed 9", "Test case", "⚡ Executed "] {
        println!("{}",json!(["scroll",line,scroll(line)]));
    }
    for s in ["", "running 0 tests\ntest result: ok. 0 passed;", "test result: ok. 1 passed;",
              "x\ntest result: ok. 1 passed; 0 failed", " test result: ok. 1 passed;",
              "test result: ok. 1 passed", "test result: ok. 11 passed;"] {
        for ok in [true,false] {
            let mut child=Command::new(std::env::current_exe().unwrap());
            child.args(["--child",s,if ok {"0"} else {"1"}]);
            let result=run_probe_child(&mut child);
            println!("\n{}",json!(["child",ok,s,result.is_ok(),result.err().map(|e|e.to_string())]));
        }
    }
    for symbol in FORBIDDEN_P9_SYMBOLS.iter().copied().chain(["","not_reFreshHost","UIRefreshControl_RefreshHost"]) {
        let s=format!("_swift_{symbol}.o");
        let hit=FORBIDDEN_P9_SYMBOLS.iter().position(|f|s.contains(f)).map_or(0, |i|i+1);
        println!("{}",json!(["symbol",s,hit]));
    }
    for (kind,marker) in markers().into_iter().enumerate() {
        for (ok,msg,other) in [(true,marker,""),(false,marker,""),(true,"",marker),
            (false,"",marker),(true,&marker[1..],""),(false,&marker[1..],"")] {
            let (stdout,stderr)=if kind%4==0 {(msg,other)} else {(other,msg)};
            let pass=if kind%4==0 {ok && stdout.contains(marker)} else {!ok && stderr.contains(marker)};
            println!("{}",json!(["probe",kind,ok,stdout,stderr,pass]));
        }
    }
    for (id,(seed,refusal)) in seeds().into_iter().enumerate() {
        let full=format!("{refusal} extra");
        let prefixed=format!("not {refusal}");
        for failures in [vec![],vec![refusal],vec!["other",&full],vec![&prefixed]] {
            for (armed,stalled) in [(true,false),(false,false),(true,true)] {
                let good=std::panic::catch_unwind(||wake(seed,refusal,&failures,armed,stalled)).is_ok();
                println!("{}",json!(["wake",id,armed,stalled,failures,good]));
            }
        }
    }
    let neg=Measure.measure("A",0.,-0.).width.to_bits()!=0;
    for text in ["","A","B","Records: 2","Loading records","❄"] {
        for (size,width) in [(17.,402.),(16.,8.),(13.5,22.),(-0.,0.),(0.,-0.),(-0.,-0.)] {
            let measured=Measure.measure(text,size,width);
            println!("{}",json!(["width",text,size.to_bits(),width.to_bits(),neg,measured.width.to_bits()]));
        }
    }
    for (a,b) in [(0,0),(0,7),(7,0),(7,7),(u32::MAX,u32::MAX),(0,u32::MAX)] {
        let status=chrome(a,b);
        println!("{}",json!(["chrome",a,b,status.is_ok(),status.err()]));
    }
}

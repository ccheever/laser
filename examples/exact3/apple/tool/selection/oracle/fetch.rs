fn fetch_record(stop:i64, status:u32, raw:&[u8]) {
    let mut calls=Vec::new();
    let answer=fetch_answer(|op,word|{
        calls.push((op,std::str::from_utf8(word).unwrap().to_string()));
        if op==stop {(status,raw.to_vec())} else {(1,Vec::new())}
    });
    println!("{}",json!({"fetch_calls":calls,"stop":stop,"status":status,"payload":hex(raw),"answer":answer}));
}

fn fetch_cases() {
    fetch_record(1,2,b"");
    fetch_record(2,2,b"carrier path error");
    fetch_record(2,2,b"x");
    fetch_record(3,2,b"spawn failed");
    fetch_record(3,2,b"");
    for stderr in [b"".as_slice(),b"failed\n",b"x\xffy\xc0\x80",b"\xe2\x82",b"\xf0\x9f\x8d\x92\xe2\x82!",b"\0\xed\xa0\x80"] {
        fetch_record(3,3,stderr);
    }
    for stdout in [b"".as_slice(),b"not JSON",b"[]",b"[[\"A\",0],[\"A\",1]]",b"[[\"a\",1],]",
                   b"[[\"\\uD83C\\uDF52\",18446744073709551615]]",b"[[\"\xff\",0]]"] {
        fetch_record(3,1,stdout);
    }
}

fn publish_cases() {
    for messages in [vec![],vec![""],vec!["a"],vec!["",""],vec!["a","","b\nc"]] {
        for single in [None,Some(""),Some("single\nline")] {
            let selected=CanvasSelection{drawers:vec!["a".into(),"b".into()],has_undrawn:true,
                refusals:messages.iter().enumerate().map(|(i,s)|(i,s.to_string())).collect(),
                single_refusal:single.map(str::to_string)};
            let answer=at_draw_publish(selected).map_err(|e|e.to_string());
            println!("{}",json!({"publish":messages,"alone":single,"answer":answer}));
        }
    }
}

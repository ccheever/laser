    let mut held=None;
    let mut state=[0;2];
    let mut header=Vec::new();
    let mut reply=String::new();
    let mut completion=0;
    loop {
        completion=match st_k::st_session(&mut state,completion).unwrap() {
            1=>{
                header.clear();
                match input.read_until(b'\n',&mut header){Ok(0)=>1,Ok(_)=>0,Err(_)=>2}
            },
            2=>match request(&mut input,&header) {
                Ok(r)=>{reply=answer(r,&mut held,seeds);0},
                Err((code,message))=>{reply=no(code,&message,&[]);if code=="frame"{3}else{0}},
            },
            3=>if writeln!(output,"{reply}").is_ok(){0}else{2},
            4=>if output.flush().is_ok(){0}else{2},
            5=>return 0,
            6=>return 2,
            _=>unreachable!(),
        }
    }
}

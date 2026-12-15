    let swapped: Vec<u8> = paths.iter().map(|p|u8::from(p.2)).collect();
    let mut state=[0u32;4];
    let mut message=String::new();
    let mut completion=0;
    loop {
        let request=crate::adapter::k::mac_publish(&swapped,completion,&mut state).unwrap();
        let (from,to)=match request {
            1|2=>{let p=&paths[state[1] as usize]; (&p.0,&p.1)}
            3|4=>{let p=&paths[state[1] as usize - 1]; (&p.1,&p.0)}
            5=>return Ok(()),
            6=>return Err(message),
            7=>{
                message.push_str(&format!(". Recover backups in {}",stage.keep().display()));
                return Err(message)
            }
            _=>panic!("invalid publication completion")
        };
        completion=match install(from,to,matches!(request,2|4)){
            Ok(())=>1,
            Err(e)=>{
                if request<=2 {message=format!("publish {}: {e}",to.display());}
                else {message.push_str(&format!(". Restore {}: {e}",from.display()));}
                2
            }
        };
    }

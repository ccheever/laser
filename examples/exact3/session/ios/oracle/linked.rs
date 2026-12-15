fn main(){
    // Also reach the linked library at an early refusal boundary that
    // cannot launch, reserve or modify a simulator.
    let err=exact_session_ios::Ios::launch_at(std::path::Path::new("app"),std::path::Path::new("/")).err().unwrap();
    assert_eq!(err,"the iOS copy needs a session directory");
    capture_leases();
    carrier::capture();
    capture_listener();
    pool::capture();
    design::capture();
    edit::capture();
    replay::capture();
    println!("// PLAN");
    design::capture_plan();
}

fn capture_listener(){
    for (i,kind) in [ErrorKind::Other,ErrorKind::BrokenPipe,ErrorKind::ConnectionReset,
        ErrorKind::ConnectionAborted,ErrorKind::NotConnected,ErrorKind::UnexpectedEof,
        ErrorKind::TimedOut,ErrorKind::WouldBlock,ErrorKind::InvalidData].into_iter().enumerate(){
        println!("pub fn test_ios_disconnect_{i}() -> bool:\n\treturn ios_disconnected({i})=={}",listener_disconnected(kind));
    }
    for (i,bytes) in ["", "x", "\n","{}\n","x\r\n"].into_iter().enumerate(){
        let (client,mut server)=UnixStream::pair().unwrap();
        server.write_all(bytes.as_bytes()).unwrap();
        server.shutdown(std::net::Shutdown::Write).unwrap();
        let mut stream=Some(BufReader::new(client));
        let answer=exchange_line(&mut stream,&Value::Null);
        let code=match answer {
            Ok(got)=>{assert_eq!(got,bytes.as_bytes());0}
            Err(e)=>{assert!(e.message.contains("before completing"));3}
        };
        assert_eq!(stream.is_some(),code==0);
        println!("pub fn test_ios_line_{i}() -> bool:\n\treturn ios_line(opened: true, failed: false, line: b{bytes:?})=={code}");
    }
    let mut closed=None;
    assert!(exchange_line(&mut closed,&Value::Null).unwrap_err().message.contains("closed"));
    println!("pub fn test_ios_line_closed() -> bool:\n\treturn ios_line(opened: false, failed: false, line: b\"\")==1");
}

fn literal(s:&[u8])->String {
    s.iter().map(|b|format!("\\x{b:02x}")).collect()
}

fn capture_leases(){
    let root=std::env::temp_dir().join(format!("lease-oracle-{}",std::process::id()));
    let child=root.join("one");
    fs::create_dir_all(&child).unwrap();
    for (i,input) in ["null","{}","{\"z\":0,\"a\":[null,true]}","10.0","{","[","\"\\uDC00\"","x","[1,]","1e9999","true\n  ?"].iter().enumerate(){
        fs::write(child.join("lease.json"),input).unwrap();
        let result=exact_apple_tool::simulator::leases(&root);
        println!("pub fn test_ios_lease_{i}() -> bool:\n\tfacets fuel");
        println!("\tvar dst: FixedArray[u8,128]=fixed_new()\n\tvar diag: FixedArray[u8,128]=fixed_new()\n\tvar tape: FixedArray[u32,64]=fixed_new()");
        println!("\tlet n=ios_lease_json(s: b\"{}\", at: 0, finish: false, edit tape: tape.as_mut_slice(), edit dst: dst.as_mut_slice(), edit diagnostic: diag.as_mut_slice())",literal(input.as_bytes()));
        match result {
            Ok(list)=>{
                let text=serde_json::to_vec(&list).unwrap();
                println!("\tif n!={}: return false",text.len()-1);
                println!("\tif ios_lease_json(s: b\"\", at: as_u32(n), finish: true, edit tape: tape.as_mut_slice(), edit dst: dst.as_mut_slice(), edit diagnostic: diag.as_mut_slice())!={}: return false",text.len());
                println!("\treturn dst.as_slice().eq_at(0,b\"{}\")",literal(&text));
            }
            Err(msg)=>println!("\treturn n==-{} and diag.as_slice().eq_at(0,b\"{}\")",msg.len()+2,literal(msg.as_bytes()))
        }
    }
    fs::remove_dir_all(root).unwrap();
}

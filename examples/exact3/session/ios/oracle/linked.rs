fn main(){
    // Also reach the linked library at an early refusal boundary that
    // cannot launch, reserve or modify a simulator.
    let err=exact_session_ios::Ios::launch_at(std::path::Path::new("app"),std::path::Path::new("/")).err().unwrap();
    assert_eq!(err,"the iOS copy needs a session directory");
    capture_listener();
    pool::capture();
    design::capture();
    edit::capture();
    replay::capture();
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

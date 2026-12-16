// Feed a real >4 GiB logical input through the production ABI without
// allocating 4 GiB of contiguous RAM. The leading spaces are immaterial
// to Rust's trim_matches(' '), even when the last one crosses 2^32.
mod k {include!("adapter.rs");}
fn main(){
    let spaces=vec![b' ';k::WINDOW];
    let mut buf=vec![0;k::WINDOW];
    let mut state=[0_u64;8];
    let mut bytes=0_u64;
    while bytes<=u32::MAX as u64 {
        assert_eq!(k::web_routing_link_piece(&spaces,1,&mut state,&mut buf).unwrap(),0);
        bytes+=spaces.len() as u64;
        assert_eq!(state[0],bytes);
    }
    let tail="\\a\\雪?\\ #end";
    let n=k::web_routing_link_piece(tail.as_bytes(),1,&mut state,&mut buf).unwrap();
    assert_eq!(&buf[..n as usize],"/a/雪?\\ ".as_bytes());
    let hash=tail.find('#').unwrap() as u64;
    assert_eq!(state,[bytes+hash,bytes+1,bytes+hash-1,5,1,1,2,1]);
    // Exercise the real adapter at and across a window boundary.
    let prefix="x".repeat(k::WINDOW-3);
    let text=format!("{prefix}/*a{{*/yes/*}}else{{*/no/*}}a*/");
    assert_eq!(k::cut_chunks(&text,"a",true,None,k::WINDOW).unwrap(),format!("{prefix}yes"));
    let value=format!("{prefix}💡\0x");
    let result=k::pair("probe",&value,"b",512,|a,b,d|k::web_routing_call(1,a,b,d)).unwrap();
    assert_eq!(result,format!("routeMove('select',{value},b)"));
    let row=format!("\"{prefix}💡\"");
    assert_eq!(k::list_chunks(&[row.clone(),"null".into()],k::WINDOW).unwrap(),format!("[{row},null]").as_bytes());
    assert_eq!(k::list_chunks(&[],1).unwrap(),b"[]");
    assert_eq!(k::link_chunks(&format!("{}//", " ".repeat(k::WINDOW-1)),true,false,k::WINDOW),Err(-3));
    let huge=format!("💡{value}{value}");
    let script=format!("{value}}})();</script>");
    let expected=format!("{value}{huge}}})();</script>");
    assert_eq!(k::splice("splice",&script,&huge,1).unwrap(),expected);
    assert_eq!(k::splice("splice",&value,&huge,1),Err(-3));
    assert_eq!(k::splice("splice",&value,&huge,0).unwrap(),value);
    let fields=["x\0", "url", "helpers", "send", "https://a", "g", "formatter", &huge, "https://b", "", ""];
    let rows=[0,7,3,1,1,7,0,0];
    for flags in 0..=7 {
        let mut a=[0;5];
        let mut b=[0;5];
        let flat=k::launch_text(flags,&fields,&rows,&mut a,huge.len()+256).unwrap();
        let pieces=k::launch_text(flags,&fields,&rows,&mut b,7).unwrap();
        // meta[0] splits each unpublished buffer before field expansion.
        // The published HTML, preconnect bytes and source list must match.
        assert_eq!(a[0] as usize,flat.0.len());
        let delta=["url","helpers","send","g","formatter",huge.as_str()].iter()
            .map(|field|field.len()).sum::<usize>()-6*3;
        assert_eq!(b[0] as usize+delta,pieces.0.len());
        assert!(flat==pieces && a[1..]==b[1..] && pieces.0.contains(&huge));
    }
    println!("{}",bytes+tail.len() as u64);
}

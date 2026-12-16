pub fn observer()->impl FnMut(u32)->(bool,bool,bool,bool,bool,bool,usize){
    let (tx,rx)=channel();
    let (give,results)=channel();
    let mut c=Checker{worker:Some((tx,results)),..Default::default()};
    move|seed|{
        let key=format!("k{}\0é",(seed>>9)%75);
        let sig=format!("print{}\t{}",(seed>>13)%5,(seed>>19)%3);
        let name=if seed&8==0{"a/b"}else{"a//b"};
        let j=Job{dir:"app".into(),root:name.into(),key:key.clone(),print:sig,
            inputs:vec![format!("i{}",seed>>30).into()],manifests:vec![name.into()]};
        let mut made=false;
        let answer=match (seed>>5)&7 {
            0|1=>{c.made(&key); true},
            2|3|4=>c.known(&key,||{made=true;j.clone()}),
            5|6|7=>{give.send((j,if seed&3==0{Outcome::Lost}else{Outcome::Built(seed&1==0)})).unwrap();c.poll();true},
            _=>unreachable!()
        };
        (answer,made,rx.try_recv().is_ok(),c.busy(),c.failed(&key),c.seen_passed(&key),c.done.len())
    }
}

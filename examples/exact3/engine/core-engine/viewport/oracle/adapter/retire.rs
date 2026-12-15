    match k::ce_viewport_after(first.is_some(),then.is_some()).unwrap(){
        0=>None,1=>first,2=>then,3=>{
            let mut queue=[first.unwrap(),then.unwrap()];
            let mut exchange=Exchange::default();
            Some(Box::new(move||{
                let mut op=k::ce_viewport_retire(&mut exchange.0).unwrap();
                while op!=0 {
                    assert!(matches!(op,3|4));
                    let grant=exchange.0[3] as usize;
                    let done=queue[grant-1]();
                    op=exchange.reply(1,done as _,0);
                }
                exchange.0[6]!=0
            }))
        }
        _=>unreachable!()
    }

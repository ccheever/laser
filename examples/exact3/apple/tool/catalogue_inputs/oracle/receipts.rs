pub fn receipts(){
    let mut rows=[ci::AtCiReceipt::default();2];
    let mut state=[0u32;12];
    for (worker,ticket) in [(0,0),(2,1),(1,3),(u32::MAX,u32::MAX)]{
        let before=(rows,state);
        assert_eq!(ci::at_catalogue_complete(worker,ticket,true,&mut state,&mut rows).unwrap(),0);
        assert_eq!((rows,state),before);
    }
    assert_eq!(ci::at_catalogue_complete(0,1,true,&mut state[..11],&mut rows).unwrap(),0);
    assert_eq!(ci::at_catalogue_complete(1,2,false,&mut state,&mut rows).unwrap(),2);
    assert_eq!(state[11],1);
    assert_eq!(ci::at_catalogue_complete(0,2,true,&mut state,&mut rows).unwrap(),0);
    assert_eq!(ci::at_catalogue_complete(0,1,true,&mut state,&mut rows).unwrap(),1);
    assert_eq!(ci::at_catalogue_publish(2,&rows,&mut [0;2]).unwrap(),-2);
}

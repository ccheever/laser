fn collection() {
    for (app,name) in [("",""),("app","name"),("ap","pname"),("🍎","梨"),("test","a long collection name deliberately chosen to span a block boundary")] {
        println!("collection_id {} {} x{}{}",app.len(),door::collection_id(app,name).unwrap(),hex(app.as_bytes()),hex(name.as_bytes()));
    }
    use door::*;
    use store::Refusal::*;
    for (code,why) in [
        (0,Gap(1)),(1,WrongSource),(2,WrongCollection),(3,WrongShape),(4,WrongKey),
        (5,WrongNumber),(6,WrongSpan),(7,WrongPage),(8,StaleTicket),(9,StatePrecondition),
        (11,Aborted),(12,Unposted),(13,LostAuthority),(14,Full),(15,Busy),(16,IncompatibleStore),
        (17,DamagedStore),(18,Exhausted),(19,LostReply),(20,HostFailure),(21,SchemaChanged),
        (22,OversizeDemand(store::DemandSize{size:store::Size{actual:9,limit:8},before:0,after:0})),
        (23,LeaseExists),(26,GenerationExhausted),(27,TooManyTickets),(28,StrictRequired)
    ] {
        let msg=ReplaceRefusal::Store(why).to_string();
        println!("reason 4 {code} 0 x{}",hex(msg.as_bytes()));
    }
    for (code,why) in [
        OriginRefusal::SourceAssigned,OriginRefusal::IdCollision,OriginRefusal::InvalidCatalog,
        OriginRefusal::Descriptor,OriginRefusal::NotOpen,OriginRefusal::Damaged,OriginRefusal::RecoveryRequired
    ].into_iter().enumerate(){
        let msg=ReplaceRefusal::Port(why).to_string();
        println!("reason 3 {code} 0 x{}",hex(msg.as_bytes()));
    }
    let op=OperationId{epoch:5,counter:1};
    let head=OriginHead::default();
    let operations=[
        CollectionOp::Open{app_id:"app".into(),name:"items".into()},
        CollectionOp::Edit(Edit{collection:2,op,expected_head:head,writes:vec![]}),
        CollectionOp::Read{from:store::Cut::Low,limit:9},
        CollectionOp::Replace{rows:vec![]},
        CollectionOp::CommitPage(Box::new(PageCommit{load_id:None,page:1,final_page:true,rows:vec![],next_token:None})),
    ];
    let replies=[
        CollectionReply::Opened(Ok(head)),
        CollectionReply::Edited(EditDelivery::Reconcile{op}),
        CollectionReply::Read(Err(OriginRefusal::Damaged)),
        CollectionReply::Replaced(Err(ReplaceRefusal::NotOpened)),
        CollectionReply::Paged(Box::new(Err(PageRefused::DifferentRows))),
    ];
    for (index,(a,b)) in operations.iter().zip(replies).enumerate() {
        println!("collection {index} {} {}",a.kind() as u32,b.kind() as u32);
    }
    for (index,why) in [
        PageRefused::DifferentRows,
        PageRefused::Replace(ReplaceRefusal::NotServed),
        PageRefused::Replace(ReplaceRefusal::NotOpened),

    ].iter().enumerate() {
        println!("reason {index} 0 0 x{}",hex(why.to_string().as_bytes()));
    }
    for (actual,limit) in [(0,0),(1,8),(u64::MAX,u64::MAX)] {
        let why=ReplaceRefusal::Store(store::Refusal::OversizeBatch(store::Size{actual,limit}));
        println!("reason 5 {actual} {limit} x{}",hex(why.to_string().as_bytes()));
    }

    let origin=|tag:u32, index:u64, detail:u32, a:&str, b:&str, why| {
        let msg=ReplaceRefusal::Port(why).to_string();
        println!("origin {tag} {index} {detail} {} {} x{}{}{}",a.len(),b.len(),hex(a.as_bytes()),hex(b.as_bytes()),hex(msg.as_bytes()));
    };
    for name in ["","items","🐈\"\n\0\u{301}\u{7f}\u{20}\\","a quote'"] {
        origin(7,0,0,"",name,OriginRefusal::ProductLinks{name:name.into()});
        origin(8,0,0,"bücher",name,OriginRefusal::OtherApp{app:"bücher".into(),name:name.into()});
    }
    for n in [0usize,1,8,usize::MAX] {
        origin(9,n as u64,0,"","",OriginRefusal::EditSize(n));
        origin(10,n as u64,0,"","",OriginRefusal::KeyPresent{index:n});
        origin(11,n as u64,0,"","",OriginRefusal::KeyMissing{index:n});
    }
    for (i,reason) in [store::Invalid::Version,store::Invalid::Length,store::Invalid::Tag,store::Invalid::Trailing,store::Invalid::Number,store::Invalid::Text,store::Invalid::Source,store::Invalid::Collection,store::Invalid::Shape,store::Invalid::Projection,store::Invalid::Span,store::Invalid::Page].into_iter().enumerate() {
        origin(12,19,i as u32,"","",OriginRefusal::InvalidWrite{index:19,reason});
        origin(13,0,i as u32,"","",OriginRefusal::InvalidWindow(reason));
    }
    for (i,reason) in [store::origin::StoreWhy::CorrectKeySize,store::origin::StoreWhy::UseApplicationKey,store::origin::StoreWhy::ReduceBatch,store::origin::StoreWhy::OpenAsCurrentWriter,store::origin::StoreWhy::RetryWhenAvailable,store::origin::StoreWhy::FreeSpaceAndRetry,store::origin::StoreWhy::ReopenStore,store::origin::StoreWhy::UseByteStoreDirectory,store::origin::StoreWhy::UseCompatibleBuild,store::origin::StoreWhy::RestoreIntactStore].into_iter().enumerate() {
        origin(14,0,i as u32,"","",OriginRefusal::Store(reason));
    }
}

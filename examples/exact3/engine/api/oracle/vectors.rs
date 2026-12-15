mod protocol;
// Run independently of the K artifact. Only Rust decides expected outputs.
use exact_engine_api::*;
use exact_scene::Target;
use exact_collection_door as door;
use exact_collection_api as store;
use std::io::{self, BufRead};

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}

fn next(x: &mut u64) -> u64 {
    *x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *x
}

fn arrival(bits: u64, observed: Option<u64>) {
    let v=Arrival::try_from(f64::from_bits(bits)).and_then(|a| match observed {
        None=>Ok(a), Some(o)=>a.with_observation(f64::from_bits(o))
    });
    let (a,b) = v.map_or((0,0),|a|(!a.ms().to_bits(),a.observed_ms().map_or(0,|ms|!ms.to_bits())));
    println!("arrival {bits} {} {} {a} {b}",observed.is_some() as u8,observed.unwrap_or(0));
}

fn text(offset:u32,count:u32,data:&[u8]) {
    let record=Observation{value_offset:offset,value_count:count,..Default::default()};
    let code=observation_text(record,data).map_or_else(|e|e,|s|{
        assert_eq!(s.as_ptr(),data[offset as usize..].as_ptr());
        assert_eq!(s.len(),count as usize);
        Verdict::Accepted
    });
    println!("text {offset} {count} {} x{}",code as u32,hex(data));
}

fn scroll(v:&[u64]) {
    let target=Target::new(v[2],v[3] as u32,v[4] as u32);
    let (r,bytes)=scroll_observation(v[0],v[1] as u32,target,f64::from_bits(v[5]),f64::from_bits(v[6]),v[7]!=0);
    println!("scroll {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} x{}",
        v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7],r.session,r.generation,r.revision,r.node,
        r.node_generation,r.interaction,r.kind,r.phase,r.value_offset,r.value_count,hex(&bytes));
}

fn draw(v:&[u64]) {
    let first=DrawSession::new(v[0]).advance();
    let other=DrawSession::new(v[3]).advance();
    let shown=Acknowledgement::new(v[0],v[1],v[2] as u32);
    let a=CanvasAcknowledgement::new(&first,shown);
    let result=a.for_incarnation(if v[4]==1 { &first } else { &other });
    if let Ok(h)=result {assert_eq!(h,shown)}
    println!("draw {} {} {} {} {} {}",v[0],v[1],v[2],v[3],v[4],result.err().unwrap_or(Verdict::Accepted) as u32);
}

fn viewport(v:&[u64]) {
    let mut s=ViewportSample::default();
    let mut it=v[7..].iter().map(|x|f32::from_bits(*x as u32));
    [s.width,s.height,s.font,s.safe_area.top,s.safe_area.right,s.safe_area.bottom,s.safe_area.left,s.keyboard_height]=
        std::array::from_fn(|_|it.next().unwrap());
    s.preferences=v[6] as u32;
    s.regions.present=v[4]!=0;
    for edge in s.regions.edges.iter_mut().flatten(){*edge=it.next().unwrap()}
    let f=&mut s.fold;
    f.posture=v[0] as u8;
    f.cols=v[1] as u8;
    f.rows=v[2] as u8;
    f.segment_count=v[3] as u8;
    f.separating=v[5]!=0;
    [f.hinge_x,f.hinge_w,f.hinge_y,f.hinge_h]=std::array::from_fn(|_|it.next().unwrap());
    for rect in &mut f.segments {
        [rect.x,rect.y,rect.width,rect.height]=std::array::from_fn(|_|it.next().unwrap());
    }
    let errors=[
        "",
        "viewport width, height, and font must be finite and positive",
        "safe area insets must be finite and non-negative",
        "keyboard_height must be finite and non-negative",
        "layout region inset must be finite",
        "viewport fold posture must be 0 (continuous) or 1 (folded)",
        "viewport fold cols and rows must each be at least 1",
        "viewport fold grid exceeds maximum 4 segments",
        "1x1 viewport fold must carry 0 segments",
        "viewport fold segment_count must equal cols * rows",
        "viewport fold hinge coordinates must be finite and non-negative",
        "viewport fold segment rect must have finite non-negative dimensions",
    ];
    let code=errors.iter().position(|&e|e==s.validate().err().unwrap_or("")).unwrap();
    let data:Vec<_>=v.iter().flat_map(|n|(*n as u32).to_le_bytes()).collect();
    println!("view {code} x{}",hex(&data));
}

fn collection() {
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
}

fn main() {
    for line in io::stdin().lock().lines() {
        let line=line.unwrap();
        let (_,call)=line.split_once('|').unwrap();
        let mut words=call.split_whitespace();
        let op=words.next().unwrap();
        if op=="batch" {println!("{call}");continue}
        if op=="text" {
            text(words.next().unwrap().parse().unwrap(),words.next().unwrap().parse().unwrap(),
                 &unhex(words.next().unwrap_or("")));
            continue
        }
        if op=="shown" {shown(serde_json::from_str::<Event>(call.strip_prefix("shown ").unwrap()).unwrap().into());continue}
        let v:Vec<u64>=words.map(|s|s.parse().unwrap()).collect();
        match op {
            "arrival"|"pair"=>arrival(v[0],v.get(1).copied()),
            "scroll"=>scroll(&v),
            "draw"=>draw(&v),
            "view"=>viewport(&v),
            "mint"|"admit"|"check"|"issue"=>println!("{call}"),
            "scene"=>{
                let stamp:reply_authority::ReplyStamp=serde_json::from_str(&v[0].to_string()).unwrap();
                println!("{call} {}",stamp.scene_generation().unwrap_or(0))
            }
            _=>panic!("{call}")
        }
    }
    for raw in ["", "/", "a/b", "http://example.org/", "https://a/./b/../c#x", "/🍎?a b#😃", "scheme:abc", "/%2e/b", " //a/b "] {
        println!("location {} x{}{}",raw.len(),hex(raw.as_bytes()),hex(location_of(raw).as_bytes()));
    }
    for (app,name) in [("",""),("app","name"),("ap","pname"),("🍎","梨"),("test","a long collection name deliberately chosen to span a block boundary")] {
        println!("collection_id {} {} x{}{}",app.len(),door::collection_id(app,name).unwrap(),hex(app.as_bytes()),hex(name.as_bytes()));
    }
    for n in [0u64,1,2,3,1<<52,u64::MAX-1,u64::MAX] {
        use std::hash::{DefaultHasher,Hasher};
        let mut h=DefaultHasher::new();
        h.write_u64(n);
        println!("sip {n} {}", (h.finish()&((1<<52)-1))|(1<<52));
    }
    collection();
    wire();
    protocol::vectors();
    for n in [1,2,4294967294,4294967295,u64::MAX] {
        let stamp:reply_authority::ReplyStamp=serde_json::from_str(&n.to_string()).unwrap();
        println!("scene {n} {}",stamp.scene_generation().unwrap_or(0));
    }
    for (s,same) in [(7,0),(7,1),(8,0)] {draw(&[7,9,3,s,same])}
    let mut seed=0x7ec3;
    let edges=[0,1,1<<63,(-1.0f64).to_bits(),f64::MAX.to_bits(),f64::INFINITY.to_bits(),f64::NEG_INFINITY.to_bits(),f64::NAN.to_bits(),u64::MAX];
    for bits in edges.into_iter().chain((0..80).map(|_|next(&mut seed))) {
        arrival(bits,None);
        arrival(bits,Some(bits));
    }
    for bits in edges.into_iter().chain([10.0f64.to_bits(),0.01f64.to_bits()]) {
        scroll(&[7,11,1,33,9,bits,0x4024000000000000,bits&1]);
    }
    for data in [b"".as_slice(),b"abc",b"\xff",b"\xc0\x80",b"\xed\xa0\x80","🦊".as_bytes(),b"\xffabc\xff"] {
        for (offset,count) in [(0,data.len() as u32),(1,3),(u32::MAX,0),(0,u32::MAX)] {
            text(offset,count,data)
        }
    }
    for _ in 0..64 {
        text(1,3,&next(&mut seed).to_le_bytes());
    }
    for j in 0..128 {
        let mut data=vec![0,1,1,0,1,0,0,390.0f32.to_bits() as u64,844.0f32.to_bits() as u64,17.0f32.to_bits() as u64];
        data.resize(55,0);
        let idx=j%55;
        if j%2==0 {data[1]=2;data[2]=2;data[3]=4}
        data[idx]=if idx<4 {next(&mut seed)&255} else if j<55 {0x7fc00000} else {next(&mut seed)&0xffffffff};
        viewport(&data)
    }
}

fn shown(input: ShownInput) {
    let (event, secure)=input.into_parts();
    let (tag,t,kind,request,body)=match event {
        Event::Text{node,text}=>(2,Target::new(0,node,0),0,0,text),
        Event::Press{node}=>(1,Target::new(0,node,0),0,0,String::new()),
        Event::Submit{target}=>(9,target,0,0,String::new()),
        Event::Native{target,kind,request,value}=>(0,target,kind as u32,request,value),
        _=>panic!("unsupported fixture"),
    };
    println!("shown {tag} {} {} {} {kind} {request} {} x{}",t.revision,t.node,t.generation,secure as u8,hex(body.as_bytes()));
}

fn wire() {
    for ms in [0., -0., f64::MAX, 3., 4., 0.01] {
        let a=Arrival::try_from(ms).unwrap();
        for value in [a,a.with_observation(ms).unwrap()] {
            let json=serde_json::to_vec(&value).unwrap();
            let decoded:Arrival=serde_json::from_slice(&json).unwrap();
            assert_eq!(decoded,value);
            println!("wire {} {} x{}", ms.to_bits(),value.observed_ms().is_some() as u8,hex(&json));
        }
    }
    for source in ["https://door.example/image","", "🍎\n\"\\", "https://door.example/image/replaced"] {
        let item=exact_image_api::ImageSize{session:7,revision:1,node:3,generation:1,
            source:source.into(),width:40.,height:20.};
        let json=serde_json::to_vec(&item).unwrap();
        assert_eq!(serde_json::from_slice::<exact_image_api::ImageSize>(&json).unwrap(), item);
        println!("image {} {} {} {} {} {} {} x{}{}",item.session,item.revision,item.node,item.generation,
            item.width.to_bits(),item.height.to_bits(),source.len(),hex(source.as_bytes()),hex(&json));
    }
    shown(ShownInput::text(13,"here".into(),true));
    shown(ShownInput::key(Target::new(1,1,1),"a".into(),true));
}

use exact_model::{CapabilityInfo,Kind,Recovery};
struct Request {
    info: CapabilityInfo,
    target: String,
    method: String,
    url: String,
    headers: Vec<(String,String)>,
    body:Vec<u8>,
    forced:bool,
}
fn debug_cases() {
    let mut seed=0x73cdda;
    for (tag,kind) in [Kind::OneShot,Kind::Subscription,Kind::Durable(Recovery::Idempotent),
                       Kind::Durable(Recovery::Unknown)].into_iter().enumerate(){
        for i in 0..6{
            let sample=|idx| ["","GET","ß","🚌","\n\r\t\"","\0\\\x1f"][idx];
            let info=CapabilityInfo{ticket:u64::MAX-i as u64,session:7,generation:0,
                                    owner:next(&mut seed) as u64,kind};
            let w=Request{info,target:sample((i+1)%6).into(),method:sample(i).into(),url:sample((i+2)%6).into(),
                          headers:(0..i%3).map(|j|(sample(j).into(),sample(j+3).into())).collect(),
                          body:(0..i).map(|_|next(&mut seed) as u8).collect(),forced:i%2==0};
            let expected=include!("debug_expression.rs");
            let mut text=Vec::new();
            let mut ends=Vec::new();
            for s in [&w.method,&w.target,&w.url].into_iter().chain(w.headers.iter().flat_map(|(k,v)|[k,v])) {
                text.extend_from_slice(s.as_bytes());
                ends.push(u32::try_from(text.len()).unwrap());
            }
            let mut dst=vec![0u8;expected.len()];
            let mut encode=|n| json_k::ffi::ai_debug(w.info.ticket,w.info.session,w.info.generation,w.info.owner,
                                              tag as u32,w.forced,&text,&ends,&w.body,&mut dst[..n]).unwrap();
            assert_eq!(encode(expected.len()-1),-1);
            assert_eq!(encode(expected.len()),expected.len() as i64);
            assert_eq!(dst,expected.as_bytes());
            let offsets=ends.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
            println!("{} {} {} {} {} {} {} {} {} {}",w.info.ticket,w.info.session,w.info.generation,
                   w.info.owner,tag,w.forced,hex(&text),offsets,hex(&w.body),hex(&dst));
        }
    }
}

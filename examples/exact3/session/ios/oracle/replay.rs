pub fn capture() {
    use exact_engine_api::Kind;
    let capability=CapabilityInfo{ticket:17,session:1,generation:2,owner:3,kind:Kind::OneShot};
    let record=Record::Reply{capability:capability.clone(),reply:Reply::Called(Ok(vec![]))};
    for (i,v) in Verdict::ALL.iter().copied().enumerate() {
        let answer=Answered::Replied(v);
        let result=match Outcome::read(&record,&answer){
            Some(Outcome::Reply(actual))=>{ assert_eq!(actual,v);6 }
            None=>0, _=>unreachable!()
        };
        println!("pub fn test_ios_reply_{i}() -> bool:\n\treturn ios_outcome(tag: 13, kind: 1, verdict: {i}, opened: false)=={result} and ios_deliver({i})=={}",v.delivered());
    }
    let before=Request{capability,target:"job".into(),method:"GET".into(),url:"/stations".into(),
        headers:vec![],body:b"x".to_vec(),forced:false,cacheable:false};
    for i in 0..11 {
        let mut after=before.clone();
        let mut url="/".to_owned();
        match i{
            0=>after.cacheable=true,1=>after.capability.ticket+=1,
            2=>after.target.push('a'),3=>after.method.push('a'),4=>after.url.push('a'),
            5=>after.headers.push(("k".into(),"v".into())),6=>after.body.clear(),
            7=>after.forced=true,8=>url.push('a'),9=>{},_=>{}
        }
        let fresh=if i==9{vec![]}else{vec![after.clone()]};
        let result=compare(&("/".into(),vec![before.clone()]),&(url.clone(),fresh.clone()));
        let expected=match result{
            Ok(())=>0, Err(e) if e.message.contains("URL")=>1,Err(e)=>{assert!(e.message.contains("work"));2}
        };
        println!("pub fn test_ios_reached_{i}() -> bool:\n\tfacets fuel");
        let mut raw=vec![];
        for (k,v) in &after.headers {
            for text in [k,v] {
                raw.extend_from_slice(&(text.len() as u64).to_le_bytes());
                raw.extend_from_slice(text.as_bytes());
            }
        }
        let headers=crate::literal(&raw);
        let body=if after.body.is_empty(){""}else{"x"};
        println!("\tlet status=ios_compare(url: b\"/\", other: b{url:?}, count: 1, fresh: {})",fresh.len());
        println!("\tif status!=0: return status=={expected}");
        println!("\treturn ios_request(bind: false, ticket: 17, fresh: {}, target: b\"job\", method: b\"GET\", url: b\"/stations\", headers: b\"\", body: b\"x\", forced: false, t: b{:?}, m: b{:?}, u: b{:?}, h: b\"{headers}\", b: b{body:?}, f: {})=={}",
            after.capability.ticket,after.target,after.method,after.url,after.forced,expected==0);
    }
}

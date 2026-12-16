// Exercise the comparison portion of the original URL fixture against
// recorded event sequences without starting a simulator.
pub fn run() {
    for (start, url) in [(ROOT, UNKNOWN), (UNKNOWN, ROOT)] {
        let expect = |s:&str| if s==ROOT {shows_hello as Expect} else {refuses_by_name as Expect};
        let line=json!({"event":"refusalLine","line":format!("Exact refused {UNKNOWN}")});
        let handled=|s:&str|json!({"event":"handled","location":s,"sessions":[{
            "label":"Hello world","refusal":if s==ROOT {String::new()} else {format!("unknown {s}, open exact3:///")}
        }]});
        let cold=vec![json!({"event":"entry","via":"willConnectTo"}),line.clone(),handled(url)];
        let running=vec![line.clone(),handled(start),json!({"event":"openOwnURL","url":url}),
            json!({"event":"entry","via":"openURLContexts","url":url,"connected":true}),
            line.clone(),handled(url),json!({"event":"ownURLOpened","url":url,"opened":true})];
        for live in [false,true] {
            let input=if live {&running} else {&cold};
            let mut cases=vec![input.clone()];
            for i in 0..input.len() {
                let mut rows=input.clone();
                rows.remove(i);
                cases.push(rows);
            }
            let entry=if live {3} else {0};
            let end=if live {5} else {2};
            for (i,key,v) in [(entry,"via",json!("other")),(entry,"connected",json!(false)),
                (end,"sessions",json!([{"label":"wrong","refusal":""}])),
                (end,"sessions",json!([{"refusal":"other"}])),
                (end,"location",json!("ignored"))] {
                let mut rows=input.clone();
                rows[i][key]=v;
                cases.push(rows);
            }
            // Neither an empty array nor a non-array may borrow the next
            // event, even when that event looks exactly like the wanted session.
            for empty in [json!([]), json!({}), json!(null)] {
                let mut rows=input.clone();
                let wanted=rows[end]["sessions"][0].clone();
                rows[end]["sessions"]=empty;
                rows.insert(end+1,wanted);
                cases.push(rows);
            }
            if url==UNKNOWN {
                let mut rows=input.clone();
                rows[end]["sessions"][0]["refusal"]=json!(format!("{url}, open exact3:///"));
                cases.push(rows);
            }
            if live {
                let mut rows=input.clone();
                rows[6]["opened"]=json!(false);
                cases.push(rows);
                let mut rows=input.clone();
                rows.swap(2,3);
                cases.push(rows);
            }
            for rows in cases {
                let trace=Trace(rows);
                let result=if live {running_check(&trace,start,expect(start),url,expect(url))}
                    else {cold_check(&trace,url,expect(url))};
                println!("{}",json!(["url",json!(trace.0).to_string(),live,start,url,result.err().unwrap_or_default()]));
            }
        }
    }
}

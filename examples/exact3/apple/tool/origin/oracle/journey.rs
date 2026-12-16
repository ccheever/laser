fn laws(j:&Journey)->Vec<&'static str>{
    let result=original_laws(j);
    let mut rows=Vec::new();
    // Intern only the closed fixture alphabet. No membership tests or
    // ordering decisions are made by this conversion.
    let zero=slot_pair(0);
    let one=slot_pair(1);
    let session=format!("{CREDENTIALS}/auth.session");
    let mark=format!("{CREDENTIALS}/lease.mark");
    let store=format!("{CREDENTIALS}/auth.store");
    let labels=[SIGN_IN,SIGN_OUT,"Signed in as acct-a","Signed in as acct-b","Profile acct-a",
                ALPHA,BETA,"New note","Add note"];
    let storage=[session.as_str(),&zero[0],&zero[1],&one[0],&one[1],"unknown",&mark,&store];
    let mut push=|values:&[String],vocabulary:&[&str]| {
        rows.push(values.len() as u32);
        for s in values {
            let key=match s.as_str() {"unknown 00|00"|"unknown 11|22"|"unknown 33|44"=>"unknown",v=>v};
            rows.push(vocabulary.iter().position(|v|*v==key).expect(key) as u32);
        }
    };
    for seen in [&j.signed_out,&j.signed_in,&j.refreshed,&j.offline_seen,&j.left,&j.other,&j.other_added,&j.other_left,&j.returned]{
        push(&seen.labels,&labels);
        push(&seen.accounts,&["ka","kb","kc"]);
        push(&seen.keychain,&storage);
    }
    rows.push(j.served.len() as u32);
    for s in &j.served {
        let event=(s.method.as_str(),s.path.as_str(),s.status);
        rows.push([("GET","/ignored",200),EXPIRED,REFRESH,PROFILE].iter().position(|v|*v==event).unwrap() as u32);
    }
    for frame in &j.offline {
        rows.push(frame.len() as u32);
        for s in frame {rows.push(labels.iter().position(|v|v==s).unwrap() as u32)}
    }
    let expected=result.iter().fold(0u32,|bits,law|bits|(1<<LAW_NAMES.iter().position(|v|v==law).unwrap()));
    super::observe(serde_json::json!(["journey",[rows,j.refreshes],expected]));
    result
}
#[test]
fn collect_extra_laws(){
    for i in 0..10{
        let mut j=kept();
        match i {
            0=>j.signed_out.labels.clear(),
            1=>j.signed_in.accounts.clear(),
            2=>j.served.insert(0,served(&[("GET","/ignored",200)]).pop().unwrap()),
            3=>j.signed_in.labels.clear(),
            4=>j.returned.accounts.reverse(),
            5=>j.offline.clear(),
            6=>j.served=served(&[EXPIRED,REFRESH,PROFILE,REFRESH]),
            7=>j.signed_out.labels.push(SIGN_OUT.into()),
            8=>j.other_left.accounts.reverse(),
            _=>j=Journey::default(),
        }
        laws(&j);
    }
}

include!("row_bridge.rs");

fn sample_float(i: usize, bits: u64) -> f64 {
    match i % 17 {
        0 => -0., 1 => 0., 2 => f64::INFINITY, 3 => f64::NEG_INFINITY,
        4 => f64::NAN, 5 => f64::from_bits(1), 6 => -f64::from_bits(1),
        _ => f64::from_bits(bits)
    }
}

fn generated_rows(i: usize, n: u64, bits: u64, s: &str) {
    let now = sample_float(i, n);
    let ms = sample_float(i/17, bits);
    let kind = (n%4) as u32;
    let verdict = Verdict::ALL[bits as usize%Verdict::ALL.len()];
    let mut event = turn(kind,verdict,ms);
    let wanted = (n&8!=0).then_some(bits);
    if kind==3 { event.cause=Cause::Deliver(if n&4==0 {bits} else {n}) }
    let turns = [turn(2,Verdict::Accepted,now),event];
    let expected = cli::clock_time(&turns).to_bits();
    assert_eq!(k::ses_cli_clock_time(now,kind,verdict as u32,ms).unwrap().to_bits(),expected,"scalar {i} {kind} {verdict:?} {:x} {:x}",now.to_bits(),ms.to_bits());
    assert_eq!(clock_time(&turns).to_bits(),expected,"fold {i} {kind} {verdict:?} {:x} {:x}",now.to_bits(),ms.to_bits());
    let refusal = turns.iter().find(|t|!reference::accepted(t,wanted));
    assert_eq!(first_refusal(&turns,wanted).map(|t|t.verdict),refusal.map(|t|t.verdict));

    let host = n&1!=0;
    let supplied = wanted.is_some();
    let action = if verdict.delivered() {
        u32::from(matches!(verdict,Verdict::CommitRefused|Verdict::ReplyRefused))
    } else if !host && verdict==Verdict::StaleGeneration {2}
    else if (!host||supplied) && verdict==Verdict::OwnerGone {3} else {4};
    assert_eq!(k::ses_cli_delivery(host,supplied,verdict as u32).unwrap(),action);
    assert_eq!(detail(0,s,s),format!("{s}: {s}"));
    assert_eq!(render(|dst|k::ses_cli_summary(n,bits,dst)),format!("{n} tests, {bits} failed"));
    let expected=match action {2=>format!("answering {n}: the session abandoned this release by restoring a checkpoint"),3=>format!("answering {n}: the request's owner lease has changed"),_=>format!("answering {n}")};
    assert_eq!(answering(n,action),expected);
    let mut keys = [0; 67];
    for (j,key) in keys.iter_mut().enumerate(){ *key=bits.wrapping_add(j as u64*128); }
    let keys = &keys[..(n as usize%68)];
    let work = [n,bits,0,u64::MAX,bits,bits.wrapping_add(128*65)];
    let mut selected = [0;6];
    let count = k::ses_cli_filter(host,true,keys,&work,&mut selected).unwrap();
    let expected = work.iter().enumerate().filter(|(_,key)|keys.contains(key)!=host).map(|(i,_)|i as u32);
    assert!(selected[..count as usize].iter().copied().eq(expected));
    let found = work.iter().position(|&x|Some(x)==wanted).map_or(0,|j|j as u32+1);
    assert_eq!(k::ses_cli_capability(&work,wanted.is_some(),bits).unwrap(),found);

    let refused = (n%3) as usize;
    let unconfirmed = (bits%3) as usize;
    let left = api::Ended {
        unsaved: refused+unconfirmed+((n>>5)%3) as usize, refused, unconfirmed, within_ms: bits,
        unstored_replies: ((n>>7)%3) as usize, store_close: host.then(||s.to_owned())
    };
    assert_eq!(not_saved(&left),reference::losses(&left));
    let invalid = [0xff,n as u8];
    assert_eq!(k::ses_cli_ready(&invalid).unwrap().tag,2);
    assert!(!k::ses_cli_inspect(&invalid,0,1).unwrap());
}

fn page_edges() {
    let signal=f64::from_bits(0x7ff6746e449a7ced);
    for now in [signal,0.,-0.,f64::NAN,f64::INFINITY] {
        for ms in [signal,1.,-0.,f64::NAN,f64::NEG_INFINITY] {
            for kind in 0..=2 {
                for verdict in [Verdict::Accepted,Verdict::Queued] {
                    let turns=[turn(2,Verdict::Accepted,now),turn(kind,verdict,ms)];
                    let expected=cli::clock_time(&turns).to_bits();
                    assert_eq!(k::ses_cli_clock_time(now,kind,verdict as u32,ms).unwrap().to_bits(),expected,"scalar {kind} {verdict:?} {:x} {:x}",now.to_bits(),ms.to_bits());
                    assert_eq!(clock_time(&turns).to_bits(),expected,"fold {kind} {verdict:?} {:x} {:x}",now.to_bits(),ms.to_bits());
                }
            }
        }
    }
    for length in [0,1,63,64,65,129] {
        let turns: Vec<_> = (0..length).map(|i|turn(1, if i==64 {Verdict::Queued} else {Verdict::Accepted},1.)).collect();
        assert_eq!(clock_time(&turns).to_bits(),cli::clock_time(&turns).to_bits());
        assert_eq!(first_refusal(&turns,None).is_some(),length>64);
    }
    let left = api::Ended {unsaved:3,refused:1,unconfirmed:1,within_ms:1000,unstored_replies:1,store_close:Some("💾".repeat(4096))};
    assert_eq!(not_saved(&left),reference::losses(&left));
}

fn changed_slots() {
    let source = r#"component App
  state count = 0
  state rows = [0, 1, 2]
  state title = "first"
  derive twice = count + count
  view
    text twice
"#;
    let p=contract::compile(source).unwrap();
    let trace="journal_changes";
    let mut session=launch(trace,&p,0.,true).unwrap();
    for (count,rows,title) in [
        (-0.,vec![-0.,1.,2.],"second"),
        (3.,vec![0.,1.,2.],"second"),
        (3.,vec![0.,1.,3.],"third"),
        (4.,vec![1.,2.],"third"),
        (4.,vec![],""),
        (5.,vec![],""),
    ] {
        let values = [Value::Number(count),Value::list(rows.into_iter().map(Value::Number).collect()),Value::str(title)];
        let prior:Vec<_>=(0..3).map(|id|session.slot(SlotsId(id)).unwrap().clone()).collect();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("journal start"); }
        let actual=session.write_slots((0..3).rev().map(|i|(SlotsId(i),values[i as usize].clone())).collect(),vec![]).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("journal finish"); }
        assert!(actual.windows(2).all(|pair|pair[0].0<pair[1].0));
        for (i,(a,b)) in prior.iter().zip(values.iter()).enumerate() {
            let yes = actual.contains(&SlotsId(i as u32));
            assert_eq!(a != b, yes);
            let measure = |v:&Value| if let Value::List(xs)=v {xs.len() as u64} else {u64::MAX};
            let mut numbers = vec![];
            let mut data = vec![];
            let mut split=0;
            match (a,b) {
                (Value::List(x),Value::List(y)) if x.len()==y.len() => {
                    numbers.extend(x.iter().chain(y.iter()).map(|v|v.as_number().unwrap().to_bits()));
                }
                (Value::Number(x),Value::Number(y)) => numbers.extend([x.to_bits(),y.to_bits()]),
                _ => {
                    data=a.to_bytes();
                    split=data.len();
                    data.extend_from_slice(&b.to_bytes());
                }
            }
            record_bytes(trace,96,&data,&numbers,&[i as u64,3,measure(a),measure(b),split as u64],0,&[yes as u64]);
        }
    }
}

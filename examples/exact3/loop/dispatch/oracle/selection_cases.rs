include!("pick.rs");

fn selection_case(i:usize,x:u64,units:&Units) {
    let platform=if x&1==0 {Platform::Macos} else {Platform::Linux};
    let tier=Tier::EVERY[i%3];
    let mut commands=vec![];
    for j in 0..4 {
        if j>1 && x&(2<<j)!=0 { continue }
        let mut command=Command{command:j.to_string(),..Default::default()};
        command.units.push(units.units[j].id.clone());
        if j==1 && x&512!=0 {command.units.push(units.units[2].id.clone());}
        commands.push(command);
    }
    let mut only=Vec::new();
    let id=|j:usize|units.units[j%4].id.as_str();
    let a=id(x as usize);
    let b=id((x>>12) as usize);
    let ch=char::from_u32((x%0x110000) as u32).unwrap_or('☐');
    match i%10 {
        0=>{},
        1=>only.push(format!("{a},{b},{a}")),
        2=>only.push(format!("{a},,a,a-,{ch}")),
        3=>only.push(format!("\0\n{ch},{x}")),
        4=>only.extend([a.to_owned(),b.to_owned(),a.to_owned()]),
        5=>only.push("row-001".into()),
        6=>only.push(format!("{x},\n,{ch},a-")),
        7=>only.push(format!("{b},{a},{}","λ".repeat((x%130) as usize))),
        _=>only.push(a.to_owned()),
    }
    assert_eq!(spelling(tier,false),tier.name());
    assert_eq!(spelling(tier,true),tier.records());
    let actual=pick(units,&commands,&only,platform,tier);
    let names:Vec<_>=commands.iter().map(|r|r.command.clone()).collect();
    let reference=subset::Selection::tiered(commands,tier).select(units,platform,&only);
    match (actual,reference) {
        (Ok(Some((retained,requested))),Ok(s))=>{
            assert!(retained.iter().map(|&k|&names[k as usize]).eq(s.commands.iter().map(|r|&r.command)),"closure {i} {x} {only:?}");
            let want=s.subset.unwrap();
            assert_eq!(requested.units,want.units,"names {i} {x} {only:?}");
            assert_eq!(requested.flags,want.flags,"flags {i} {x} {only:?}");
        }
        (Ok(None),Ok(s))=>assert!(s.subset.is_none() && s.commands.len()==names.len()),
        (Err(a),Err(b))=>assert_eq!(a,b,"refusal {i} {x} {only:?}"),
        _=>panic!("selection {i} {x} {only:?}"),
    }
    let input=match i%23 {
        0=>"daily".to_owned(),1=>"all".to_owned(),2=>"hourly".to_owned(),
        3=>format!("\\\"\r\t\n\0{ch}"),4=>format!("{}\n",char::from_u32((x%256) as u32).unwrap()),
        _=>format!("{ch} {x}"),
    };
    assert_eq!(parse_tier(&input),Tier::parse(&input),"tier {i} {x} {input:?}");
    let expected=Subset{units:only,flags:vec![]};
    assert_eq!(stem(&input,&expected.units),expected.record_stem(&input),"stem {i} {x}");
}

fn diagnostic(name:&str,arity:usize)->&'static str {
    let slot=match name {
        "arrive_slow_radius"=>0,
        "blend_weight"=>1,
        "cand_facing"=>2,
        "cand_vel"=>3,
        "follow_empty"=>4,
        "follow_idx"=>5,
        "follow_waypoint"=>6,
        "hz_zero"=>7,
        "negative_scalar"=>8,
        "non_finite_translation"=>9,
        "non_finite_vec"=>10,
        "non_unit_rotation"=>11,
        "priority_empty"=>12,
        "priority_plane"=>13,
        "priority_speed"=>14,
        "priority_tilt"=>15,
        "school_len"=>16,
        "school_missing_pose"=>17,
        _=>unreachable!()
    };
    match port_ffi::st_diagnostic(slot,u32::try_from(arity).expect("diagnostic arity exceeds K range")).unwrap() {
        340=>"E0340",
        341=>"E0341",
        342=>"E0342",
        343=>"E0343",
        344=>"E0344",
        345=>"E0345",
        346=>"E0346",
        347=>"E0347",
        348=>"E0348",
        349=>"E0349",
        350=>"E0350",
        351=>"E0351",
        352=>"E0352",
        353=>"E0353",
        354=>"E0354",
        355=>"E0355",
        356=>"E0356",
        357=>"E0357",
        _=>unreachable!()
    }
}

fn render(name:&str, args:&[(&dyn std::fmt::Display, &dyn std::fmt::Debug)])->String {
    let code=diagnostic(name,args.len())[1..].parse().unwrap();
    let debug=port_ffi::st_debug_mask(code).unwrap();
    let mut bytes=String::new();
    let mut ends=Vec::new();
    use std::fmt::Write;
    for (i,(display,repr)) in args.iter().enumerate(){
        if debug & (1<<i)==0 {write!(bytes,"{display}").unwrap();}
        else {write!(bytes,"{repr:?}").unwrap();}
        ends.push(bytes.len().try_into().unwrap());
    }
    // The longest fixed template fits in 512 bytes. A field occurs at most three times.
    let mut dest=vec![0;512+3*bytes.len()];
    let n=port_ffi::st_message(code,bytes.as_bytes(),&ends,&mut dest).unwrap() as usize;
    assert!(n<=dest.len());
    dest.truncate(n);
    String::from_utf8(dest).unwrap()
}

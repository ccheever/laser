fn diagnostic(name:&str,arity:usize)->&'static str {
    let slot=match name {
        "batch_mismatch"=>0,
        "collider_unplaced_inner"=>1,
        "contact_repeat"=>2,
        "contact_self"=>3,
        "heights_changed_inner"=>4,
        "query_unplaced_inner"=>5,
        "ray_direction"=>6,
        "ray_max"=>7,
        "ray_origin"=>8,
        "shape_box"=>9,
        "shape_capsule"=>10,
        "shape_sphere"=>11,
        "shear_inner"=>12,
        "sweep_motion"=>13,
        "unplaced_offset"=>14,
        "unplaced_pose"=>15,
        "unplaced_size"=>16,
        "unplaced_stretched"=>17,
        _=>unreachable!()
    };
    match port_ffi::co_diagnostic(slot,u32::try_from(arity).expect("diagnostic arity exceeds K range")).unwrap() {
        302=>"E0302",
        303=>"E0303",
        304=>"E0304",
        313=>"E0313",
        314=>"E0314",
        315=>"E0315",
        316=>"E0316",
        300=>"E0300",
        301=>"E0301",
        305=>"E0305",
        306=>"E0306",
        307=>"E0307",
        308=>"E0308",
        309=>"E0309",
        310=>"E0310",
        311=>"E0311",
        312=>"E0312",
        319=>"E0319",
        _=>unreachable!()
    }
}

fn render(name:&str, args:&[(&dyn std::fmt::Display, &dyn std::fmt::Debug)])->String {
    let code=diagnostic(name,args.len())[1..].parse().unwrap();
    let debug=port_ffi::co_debug_mask(code).unwrap();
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
    let n=port_ffi::co_message(code,bytes.as_bytes(),&ends,&mut dest).unwrap() as usize;
    assert!(n<=dest.len());
    dest.truncate(n);
    String::from_utf8(dest).unwrap()
}

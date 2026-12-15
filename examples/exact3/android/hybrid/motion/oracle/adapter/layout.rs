    let mut op=0;
    let mut success=false;
    let mut value=[0;4];
    loop {
        op=crate::ah_k::ah_layout_motion_observe(op,timing.is_some(),success,&[x,y,width,height].map(f64::to_bits),&mut value).unwrap();
        success=match op {
            1=>engine.set_layout_transition(node,&Transitions(vec![timing.clone().unwrap()])).is_ok(),
            2=>{engine.remove(node);true},
            3=>{
                let [x,y,z,w]=value.map(f64::from_bits);
                engine.observe(Change{node,property:Property::Layout,value:Value{x,y,z,w,oklab:false},velocity:None}).is_ok()
            }
            4=>return true,
            _=>return false,
        };
    }

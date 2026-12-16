    let timed = super::vm::select(5,curve as u32 as u64,0)!=0;
    let mut op = crate::ah_k::ah_jni_observe(0,timed,false).unwrap();
    let mut timing = None;
    loop {
        let ok = match op {
            0 => return 0,
            1 => {
                timing = crate::gestures::android_transition(
                    TransitionProperty::All, curve, duration, delay, [p1,p2,p3,p4],
                );
                timing.is_some()
            }
            2 => crate::layout_motion::observe(engine,id as u64,[x,y,width,height],timing.take()),
            3 => return 1,
            _ => unreachable!(),
        };
        op = crate::ah_k::ah_jni_observe(op,timed,ok).unwrap();
    }

    let active=engine.is_active(id as u64,Property::Layout);
    let mut op=crate::ah_k::ah_jni_sample(1,!out.is_null(),active,0).unwrap();
    let mut value=None;
    loop {
        match op {
            0=>return 0,
            2=>{
                let length:extern "C" fn(JNIEnv,JDoubleArray)->JSize=std::mem::transmute(env_fn(env,FN_GET_ARRAY_LENGTH));
                op=crate::ah_k::ah_jni_sample(2,true,active,length(env,out)).unwrap();
            }
            3=>{
                value=engine.sampled_value(id as u64,Property::Layout);
                op=crate::ah_k::ah_jni_sample(3,value.is_some(),active,0).unwrap();
            }
            4=>{
                let v=value.unwrap();
                let set:extern "C" fn(JNIEnv,JDoubleArray,JSize,JSize,*const JDouble)=std::mem::transmute(env_fn(env,FN_SET_DOUBLE_ARRAY_REGION));
                let mut bits=[0u64;4];
                let count=crate::ah_k::ah_jni_rectangle(
                    v.x.to_bits(),v.y.to_bits(),v.z.to_bits(),v.w.to_bits(),&mut bits
                ).unwrap();
                if count==0 {return 0;}
                set(env,out,0,count as i32,bits.map(f64::from_bits).as_ptr());
                return 1;
            }
            _=>unreachable!(),
        }
    }

use exact_game_core::data::refusal::{Argument as ReceiptArg,Refusal as Receipt};
include!(env!("REFUSAL_SOURCE"));

fn receipt(data:&mut Vec<u8>,r:Receipt){
    let mut payload=vec![];
    let mut fields=vec![];
    for arg in &r.arguments {
        let mut span=|v:&[u8]|{
            let at=payload.len() as u64;
            payload.extend_from_slice(v);
            at|((v.len() as u64)<<32)
        };
        let bits=match arg {
            ReceiptArg::Unsigned(n)|ReceiptArg::Float64(n)=>*n,
            ReceiptArg::Float(f)=>u64::from(*f),
            ReceiptArg::Owned(s)=>span(s.as_bytes()),
            ReceiptArg::Text(s)=>span(s.as_bytes()),
            ReceiptArg::Nested(v)=>{
                let mut buf=vec![];
                v.write(|b|{buf.extend_from_slice(b); Ok::<_,()>(())}).unwrap();
                span(&buf[1..])
            },
            _=>unreachable!()
        };
        fields.push(bits);
    }
    let mut encoded=vec![];
    r.write(|b|{encoded.extend_from_slice(b); Ok::<_,()>(())}).unwrap();
    for v in [r.code[1..].parse().unwrap(),u32::try_from(fields.len()).expect("length exceeds the target format"),u32::try_from(payload.len()).expect("length exceeds the target format"),u32::try_from(encoded.len()).expect("length exceeds the target format")]{
        data.extend(v.to_le_bytes());
    }
    for v in fields {data.extend(v.to_le_bytes());}
    data.extend(payload);
    data.extend(encoded);
}

fn receipts(){
    let mut rows=vec![];
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    receipt(&mut rows,*std::panic::catch_unwind(||original::no_clip(12379813811603051520,110)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::no_space(12379813811603051520,110)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::fade_missing(130,131)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::blend_fraction(12379813811603051520,12379813811603051521)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::play_phase("west/灯".to_string(),131,132)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::missing_transform(130,131,"west/灯".to_string())).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::sample_empty()).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::channel_kind("west/灯".to_string(),"west/灯".to_string(),"message","message")).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::space_weights("west/灯".to_string(),1.125,2.125,3.125,4.125,5.125)).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::blend_param("west/灯".to_string(),f32::from_bits(0x80000001),f32::from_bits(0x80000002))).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,*std::panic::catch_unwind(||original::advance_blend_param(130,131,"west/灯".to_string(),f32::from_bits(0x80000003),f32::from_bits(0x80000004))).unwrap_err().downcast::<Receipt>().unwrap());
    receipt(&mut rows,original::clip("west/灯".to_string(),original::rotation()).data);
    receipt(&mut rows,original::flipbook("west/灯".to_string()).data);
    receipt(&mut rows,original::length(130,131).data);
    receipt(&mut rows,original::duplicate_channel("west/灯".to_string()).data);
    receipt(&mut rows,original::empty_channel("west/灯".to_string()).data);
    receipt(&mut rows,original::key("west/灯".to_string(),110,original::rotation()).data);
    receipt(&mut rows,original::key_tick(130).data);
    receipt(&mut rows,original::finite("message").data);
    receipt(&mut rows,original::rotation().data);
    receipt(&mut rows,original::frame().data);
    receipt(&mut rows,original::cubic(original::rotation(),original::rotation(),original::rotation()).data);
    receipt(&mut rows,original::vector(f32::from_bits(0x80000000),f32::from_bits(0x80000001),f32::from_bits(0x80000002),f32::from_bits(0x80000003)).data);
    receipt(&mut rows,original::cubic_bound(original::Scientific(0.125)).data);
    receipt(&mut rows,original::cubic_rotation(original::Fixed3(0.125),original::Fixed3(1.125),2.125).data);
    receipt(&mut rows,original::marker("west/灯".to_string(),131).data);
    receipt(&mut rows,original::root().data);
    receipt(&mut rows,original::space("west/灯".to_string(),original::rotation()).data);
    receipt(&mut rows,original::points().data);
    receipt(&mut rows,original::point_clip(12379813811603051520).data);
    receipt(&mut rows,original::rising().data);
    receipt(&mut rows,original::triangle(130,131,132).data);
    receipt(&mut rows,original::thin_triangle(130,131,132,3.125).data);
    receipt(&mut rows,original::duplicate("message","west/灯".to_string()).data);
    receipt(&mut rows,original::collision("message","west/灯".to_string(),"west/灯".to_string(),"message",12379813811603051524).data);
    receipt(&mut rows,original::parameter("west/灯".to_string(),f32::from_bits(0x80000001),f32::from_bits(0x80000002)).data);
    receipt(&mut rows,original::spring(f32::from_bits(0x80000000),f32::from_bits(0x80000001),f32::from_bits(0x80000002),133,original::rotation()).data);
    receipt(&mut rows,original::spring_finite().data);
    receipt(&mut rows,original::spring_rate().data);
    receipt(&mut rows,original::spring_stiffness().data);
    receipt(&mut rows,original::spring_mass().data);
    receipt(&mut rows,original::spring_damping().data);
    receipt(&mut rows,original::spring_swing().data);
    receipt(&mut rows,original::spring_speed().data);
    receipt(&mut rows,original::spring_turns(original::Scientific(0.125)).data);
    std::panic::set_hook(hook);
    emit("receipts",&rows,45);
}

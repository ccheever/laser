    let cubic=sampler.get("interpolation").text().ok()==Some("CUBICSPLINE");
    let mut state=[0;2];
    let mut ticks=vec![];
    loop{
        let c=ab_bridge::ab_times(&input.d,bin,hz,cubic,&mut state,&mut ticks).unwrap();
        let key=||format!("{location}.keys[{}]",state[1]);
        return match c{
            0=>Ok((ticks,state[0])),
            254=>{ticks.resize(state[0]as usize,0);continue;}
            1=>Err(no("A-model-keys",&location,"times must be float SCALAR")),
            2=>Err(no("A-model-cubic-count",&location,"a cubic sampler needs at least two keys; add a key or use step or linear interpolation")),
            3=>Err(no("A-model-keys",&location,"key count exceeds the model record bound")),
            4=>Err(no("A-model-keys",&key(),"time is not finite or outside 0..65535 ticks")),
            5=>Err(no("A-model-key-order",&key(),"times must increase and remain distinct when rounded to ticks")),
            6=>Err(no("A-model-keys",&location,"clip length exceeds 65535 ticks")),
            _=>Err(no("A-model-keys",&key(),crate::gltf_document::MESSAGES[c as usize])),
        }
    }
}
fn quantize(time:f32,hz:u32)->Option<u32>{
    let tick=ab_bridge::ab_quantize(time.to_bits(),hz).unwrap();
    (tick!=u32::MAX).then_some(tick)
}

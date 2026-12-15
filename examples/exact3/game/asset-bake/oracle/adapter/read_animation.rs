    let Json(t,text)=json;
    let (mut sources,mut rest)=(vec![],vec![]);
    for node in nodes{
        let p=node.rest.translation;
        sources.push(node.source);
        rest.extend([node.parent,p.x.to_bits(),p.y.to_bits(),p.z.to_bits(),0]);
    }
    let mut state=[0;16];
    let mut ids=vec![0;rows.len()];
    let mut used=vec![0;nodes.len()];
    let mut spans=vec![0;nodes.len()*6];
    let (mut ticks,mut keys,mut markers,mut times,mut order)=(vec![],vec![],vec![],vec![],vec![]);
    let mut out=Vec::new();
    let string=|a:u32,b:u32|std::str::from_utf8(&text[a as usize..b as usize]).unwrap();
    for i in 0..rows.len(){
        loop{
            match ab_bridge::ab_read_animation(t,text,bin,i as u32,hz,common_root,&sources,&rest,&mut ids,
                &mut state,&mut used,&mut spans,&mut ticks,&mut keys,&mut markers,&mut times,&mut order).unwrap(){
                0=>break,
                254=>ticks.resize(state[3]as usize,0),
                253=>keys.resize(state[4]as usize,0),
                252=>{
                    let n=state[5]as usize;
                    markers.resize(2*n,0);
                    times.resize(n,0);
                    order.resize(n,0);
                }
                code=>return Err(animation_fault(i,&state,code)),
            }
        }
        let name=string(state[0],state[1]);
        let length=state[2];
        let curve=|start:u32,len:u32|keys[start as usize..(start+len)as usize].chunks_exact(14).map(unpack_key);
        let curves=spans.chunks_exact(2).map(|r|curve(r[0],r[1]).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut sim=Clip::build(name,length);
        if state[7]!=0{
            sim=sim.channel("root",Kind::Vec3,curve(state[6],state[7]).map(named).collect()).root("root");
        }
        for &j in &order[..state[5]as usize]{
            let k=j as usize;
            sim=sim.marker(times[k]as u32,string(markers[k*2],markers[k*2+1]));
        }
        let simulation=sim.finish().map_err(|_|animation_fault(i,&state,24))?;
        #[cfg(debug_assertions)]
        {
            budget.allocated+=name.len()+std::mem::size_of::<BakedAnimation>()
                +curves.capacity()*std::mem::size_of::<Vec<CurveKey>>()
                +curves.iter().map(|v|v.capacity()).sum::<usize>()*std::mem::size_of::<CurveKey>();
        }
        out.push(BakedAnimation{name:name.into(),length,curves,simulation});
    }
    Ok(out)
}

fn animation_fault(i:usize,s:&[u32],code:u32)->Fault{
    let context=format!("animations[{i}]");
    let sampler=format!("{context}.samplers[{}]",s[8]);
    let channel=format!("{context}.channels[{}]",s[9]);
    let binding=format!("{channel}.samplers[{}]",s[8]);
    let accessor=format!("{sampler}.accessors[{}]",s[10]);
    let key=format!("{accessor}.keys[{}]",s[11]);
    let root=format!("{context}.rootMotion nodes[{}]",s[12]);
    let marker=format!("{context}.markers[{}]",s[13]);
    let messages=crate::gltf_document::MESSAGES;
    let c=s[14]as usize;
    match code{
        1=>no("A-model-clip-name",&context,messages[30]),
        2=>no("A-model-clip-name",&context,"clip names must be nonempty with distinct name hashes"),
        3=>no("A-model-keys",&sampler,messages[37]),
        4=>no("A-model-keys",&accessor,messages[c]),
        5=>match c{
            1=>no("A-model-keys",&accessor,"times must be float SCALAR"),
            2=>no("A-model-cubic-count",&accessor,"a cubic sampler needs at least two keys; add a key or use step or linear interpolation"),
            3=>no("A-model-keys",&accessor,"key count exceeds the model record bound"),
            4=>no("A-model-keys",&key,"time is not finite or outside 0..65535 ticks"),
            5=>no("A-model-key-order",&key,"times must increase and remain distinct when rounded to ticks"),
            6=>no("A-model-keys",&accessor,"clip length exceeds 65535 ticks"),
            _=>no("A-model-keys",&key,messages[c]),
        },
        6 if c==1=>no("A-model-keys",&sampler,"sampler output must be float VEC3 or float or normalized integer VEC4"),
        6=>no("A-model-keys",&key,messages[c]),
        7=>no("A-model-target",&channel,messages[37]),
        8=>no("A-model-target",&format!("{channel}.nodes[{}]",s[12]),"channel is outside the selected model"),
        9=>model_fault(messages[30]),
        10=>no("A-model-morph",&channel,"morph animation is unsupported"),
        11=>no("A-model-target",&channel,"channel must target translation, rotation or scale"),
        12=>no("A-model-channel",&channel,"duplicate channel for one node and path"),
        13=>no("A-model-sampler",&binding,"unknown interpolation"),
        14 if c==1=>no("A-model-keys",&binding,"output kind or count differs from its sampler"),
        14 if c==2=>no("A-model-cubic-sign",&format!("{binding}.keys[{}] to keys[{}]",s[11],s[11]+1),"export with continuous quaternion signs, or add a key between"),
        14 if c>=100=>model_fault(messages[c-100]),
        14=>no("A-model-keys",&format!("{binding}.keys[{}]",s[11]),messages[c]),
        15=>no("A-model-keys",&binding,"keys fail the clips validator; use finite, unit rotations and representable cubics"),
        16=>model_fault(messages[37]),
        17=>no("A-model-sampler",&binding,"missing sampler"),
        18=>no("A-model-root",&root,"root is outside the selected model"),
        19=>no("A-model-root",&root,"root motion needs a scene root translation starting at rest at tick zero"),
        20=>no("A-model-root-scope",&root,"place every drawable node and influencing joint under one common root before extracting motion"),
        21=>no("A-model-marker",&marker,"expected a finite float"),
        22=>no("A-model-marker",&marker,"marker time is outside the clip"),
        23=>no("A-model-marker",&marker,"marker needs a name and a time within the clip"),
        24=>no("A-model-clip",&context,"simulation content fails clip validation"),
        _=>unreachable!(),
    }
}

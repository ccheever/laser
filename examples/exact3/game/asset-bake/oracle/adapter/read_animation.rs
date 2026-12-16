    let (mut sources,mut rest)=(vec![],vec![]);
    for node in nodes{
        let p=node.rest.translation;
        sources.push(node.source);
        rest.extend([node.parent,p.x.to_bits(),p.y.to_bits(),p.z.to_bits(),0]);
    }
    read_rows(json,bin,&sources,&rest,hz,common_root,budget)
}

pub(crate) fn read_rows(json:&Json,bin:&[u8],sources:&[u32],rest:&[u32],hz:u32,common_root:u32,budget:&mut Budget)
    ->Result<Vec<BakedAnimation>>{
    let Json(t,text)=json;
    let count=match ab_bridge::ab_animation_count(t,text,hz).unwrap(){
        u32::MAX=>return Err(model_fault(crate::gltf_document::MESSAGES[47])),
        4294967294=>return Err(animation_fault(0,&[0;16],25)),
        n=>n as usize,
    };
    budget.preflight(json,bin,sources.len())?;
    let mut state=[0;16];
    let mut ids=vec![0;count];
    let mut used=vec![0;sources.len()];
    let mut spans=vec![0;sources.len()*6];
    let (mut ticks,mut keys,mut markers,mut times,mut order)=(vec![],vec![],vec![],vec![],vec![]);
    let mut out=Vec::new();
    let string=|a:u32,b:u32|std::str::from_utf8(&text[a as usize..b as usize]).unwrap();
    for i in 0..count{
        loop{
            match ab_bridge::ab_read_animation(t,text,bin,i as u32,hz,common_root,sources,rest,&mut ids,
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
        let write=|dst:&mut[u8]|ab_bridge::ab_motion_clip(text,&state,&keys,&markers,&times,&order,dst).unwrap() as usize;
        let mut data=vec![0;write(&mut [])];
        let n=write(&mut data);
        data.truncate(n);
        let simulation=exact_game_core::data::decode(&data).map_err(|_|animation_fault(i,&state,24))?;
        #[cfg(debug_assertions)]
        {
            let cap=curves.iter().map(|v|v.capacity()as u64).collect::<Vec<_>>();
            budget.allocated=ab_bridge::ab_meter(budget.allocated as u64,
                (name.len()+std::mem::size_of::<BakedAnimation>())as u32,curves.capacity()as u32,
                std::mem::size_of::<Vec<CurveKey>>()as u32,std::mem::size_of::<CurveKey>()as u32,
                &cap).unwrap()as usize;
        }
        out.push(BakedAnimation{name:name.into(),length,curves,simulation});
    }
    Ok(out)
}

fn animation_fault(i:usize,s:&[u32],code:u32)->Fault{
    let ids=["A-model","A-model-clip-name","A-model-keys","A-model-cubic-count","A-model-key-order",
        "A-model-target","A-model-morph","A-model-channel","A-model-sampler","A-model-cubic-sign",
        "A-model-root","A-model-root-scope","A-model-marker","A-model-clip","A-model-rate"];
    let detail=s[14]as usize;
    let index=if detail>=100{detail-100}else{detail};
    let reason=crate::gltf_document::MESSAGES.get(index).copied().unwrap_or_default();
    let mut message=[0;384];
    let status=ab_bridge::ab_animation_error(i as u32,code,s,reason.as_bytes(),&mut message).unwrap();
    let id=(status>>32)as usize;
    let fix=if id==0{"export glTF (.gltf or .glb), indexed triangles, embedded geometry and PNG pictures"}
        else{"correct the indexed glTF item and bake again"};
    Fault::new(ids[id],String::from_utf8(message[..status as u32 as usize].to_vec()).unwrap(),fix)
}

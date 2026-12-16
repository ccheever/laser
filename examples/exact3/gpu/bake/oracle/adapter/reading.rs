    let mut step = 0;
    loop {
        let mut paths=[0u8;48];
        let seed=exact_gpu_bake::ffi::gb_reading(step,nonce,&mut paths).unwrap();
        let mut parts=std::str::from_utf8(&paths).unwrap().split('\0');
        let label=parts.next().unwrap();
        if label=="quad.wgpu" {
            fs::copy(dir.join(label),dir.join(parts.next().unwrap())).unwrap();
            break;
        }
        let frame=if label=="quad" {quads::quad_frame()}else{launch::pipelines(seed)};
        let (keyed,sources)=rewrite_frames_source_only(std::slice::from_ref(&frame)).unwrap();
        let mut events=Vec::new();
        let mut keys=Vec::new();
        let mut commands=Vec::new();
        for cmd in &keyed[0].commands {
            let (kind,h,key)=match cmd {
                Command::CreateBakedShaderModule(h,k,_) =>(0,*h,k.0),
                Command::CreateRenderPipeline(_,p)=>(1,p.shader,[0;32]),
                _=>continue,
            };
            commands.push(cmd);
            events.extend([kind,h.index,h.generation]);
            keys.extend(key);
        }
        let ids=sources.iter().flat_map(|s|s.key.0).collect::<Vec<_>>();
        let mut jobs=vec![0;commands.len()*2];
        let mut order=vec![0;commands.len()];
        let result=exact_gpu_bake::ffi::gb_fixture(&events,&keys,&ids,&mut jobs,&mut order).unwrap();
        assert_ne!(result,u64::MAX);
        let mut artifacts=Vec::new();
        for pair in jobs[..2*result as u32 as usize].chunks_exact(2){
            let Command::CreateRenderPipeline(_,p)=commands[pair[0]as usize] else {unreachable!()};
            let src=&sources[pair[1]as usize];
            let entry=bake_vulkan(&src.wgsl,&[&p.vertices],&tool).unwrap();
            assert_eq!(entry.reflection.key,src.key);
            artifacts.push(Some(entry));
        }
        let entries=order[..(result>>32)as usize].iter().map(|&i|artifacts[i as usize].take().unwrap()).collect::<Vec<_>>();
        fs::write(dir.join(parts.next().unwrap()),encode_vulkan_manifest(&entries).unwrap()).unwrap();
        fs::write(dir.join(parts.next().unwrap()),encode(&keyed[0])).unwrap();
        fs::write(dir.join(parts.next().unwrap()),encode(&frame)).unwrap();
        step+=1;
    }
}

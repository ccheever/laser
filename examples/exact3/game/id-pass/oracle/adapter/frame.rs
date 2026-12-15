    use laser_k as k;
    scene.validate()?;
    let mut ops=vec![0;18+14*scene.items.len()];
    let mut handles=[0;11];
    let mut s=k::idp_frame_begin(base_handle,cfg!(exact_baked_shaders),baked_shader.is_some(),&mut ops,&mut handles).unwrap();
    if s.status==1 {crate::encoding::value(k::idp_scene_error(10,0).unwrap(),"",&[])?;}
    let header=s.offset;
    let mut prepared=Vec::new();
    for item in &scene.items {
        let d=k::idp_draw(s.next,item.vertices.len().try_into().unwrap(),
            item.indices.len().try_into().unwrap(),item.alpha_mask.is_some()).unwrap();
        let at=s.offset;
        let masks=item.alpha_mask.as_ref().map_or(0,|m|m.alpha.len().try_into().unwrap());
        let next=k::idp_prepare(&s,&d,masks,&mut ops).unwrap();
        if next.prepared>s.prepared {prepared.push((item,d,at));}
        s=next;
    }
    s=k::idp_finish(&s,&mut ops).unwrap();
    assert_eq!(s.status,0);
    let mut bytes=vec![0;s.offset as usize];
    k::idp_header(&mut bytes,baked_shader.is_some()).unwrap();
    let mut commands=Vec::with_capacity(s.commands as usize);
    let size=Size{width:scene.width,height:scene.height};
    let color_tex=Handle::<Texture>::new(handles[0],generation);
    let color_view=Handle::<TextureView>::new(handles[1],generation);
    let depth_tex=Handle::<Texture>::new(handles[2],generation);
    let depth_view=Handle::<TextureView>::new(handles[3],generation);
    let fallback_mask_tex=Handle::<Texture>::new(handles[4],generation);
    let fallback_mask_view=Handle::<TextureView>::new(handles[5],generation);
    let sampler=Handle::<Sampler>::new(handles[6],generation);
    let shader=Handle::<ShaderModule>::new(handles[7],generation);
    let bgl=Handle::<BindGroupLayout>::new(handles[8],generation);
    let pl=Handle::<PipelineLayout>::new(handles[9],generation);
    let pipeline=Handle::<RenderPipeline>::new(handles[10],generation);
    let opaque_px=ByteRange{offset:0,length:1};
    let vs_entry=ByteRange{offset:1,length:7};
    let fs_entry=ByteRange{offset:8,length:7};
    let mut read_textures=vec![fallback_mask_tex];
    let mut slot=0;
    for &op in &ops[..s.commands as usize] {
        let cmd=match op {
            STATIC_COMMANDS
            9=>Command::CreateShaderModule(shader,ByteRange{offset:15,length:header-15},Capabilities::default()),
            33=>Command::CreateBakedShaderModule(shader,baked_shader.unwrap(),Capabilities::default()),
            13..=22|27..=30=>{
                let (item,d,at)=prepared[slot];
                let ub=Handle::<Buffer>::new(d.uniform,generation);
                let vb=Handle::<Buffer>::new(d.vertex,generation);
                let ib=Handle::<Buffer>::new(d.index,generation);
                let bg=Handle::<BindGroup>::new(d.group,generation);
                let mtex=Handle::<Texture>::new(d.mask,generation);
                let mview=Handle::<TextureView>::new(d.view,generation);
                let mask_view=if item.alpha_mask.is_some(){mview}else{fallback_mask_view};
                let buffer=|handle,len,usage|Command::CreateBuffer(handle,BufferDesc{size:len,usage});
                let write=|buffer,offset,length|Command::WriteBuffer{buffer,offset:0,bytes:ByteRange{offset,length}};
                match op {
                    13=>buffer(ub,96,BufferUsage::UNIFORM|BufferUsage::COPY_DST),
                    14=>{
                        let mut words=[0;24];
                        let matrix=item.mvp.as_flattened().iter().map(|x|x.to_bits()).collect::<Vec<_>>();
                        k::idp_uniform(&matrix,item.id,item.alpha_mask.as_ref().map_or(0,|m|m.cutoff as u32),&mut words).unwrap();
                        k::idp_bytes(&words,&mut bytes,at).unwrap();
                        write(ub,at,96)
                    }
                    15=>buffer(vb,d.vbytes as u64,BufferUsage::VERTEX|BufferUsage::COPY_DST),
                    16=>{
                        let words=item.vertices.iter().flat_map(|v|v.position.into_iter().chain(v.uv)).map(f32::to_bits).collect::<Vec<_>>();
                        k::idp_bytes(&words,&mut bytes,at+96).unwrap();
                        write(vb,at+96,d.vbytes)
                    }
                    17=>buffer(ib,d.ibytes as u64,BufferUsage::INDEX|BufferUsage::COPY_DST),
                    18=>{
                        k::idp_bytes(&item.indices,&mut bytes,at+96+d.vbytes).unwrap();
                        write(ib,at+96+d.vbytes,d.ibytes)
                    }
                    19=>{
                        let m=item.alpha_mask.as_ref().unwrap();
                        Command::CreateTexture(mtex,TextureDesc{size:Size{width:m.width,height:m.height},format:Format::R8Unorm,usage:TextureUsage::TEXTURE_BINDING|TextureUsage::COPY_DST,samples:SampleCount::One,layers:0})
                    }
                    20=>{
                        let m=item.alpha_mask.as_ref().unwrap();
                        let offset=at+96+d.vbytes+d.ibytes;
                        let base=offset as usize;
                        bytes[base..base+m.alpha.len()].copy_from_slice(&m.alpha);
                        Command::WriteTexture(mtex,Rect{x:0,y:0,width:m.width,height:m.height},ByteRange{offset,length:m.alpha.len() as u32},m.width,0)
                    }
                    21=>{read_textures.push(mtex);Command::CreateTextureView(mview,mtex)}
                    22=>{
                        slot+=1;
                        Command::CreateBindGroup(bg,bgl,vec![
                            Binding{binding:0,resource:BindingResource::Buffer(ub,0,96)},
                            Binding{binding:1,resource:BindingResource::Texture(mask_view)},
                            Binding{binding:2,resource:BindingResource::Sampler(sampler)}])
                    }
                    27=>Command::SetBindGroup(0,bg),
                    28=>Command::SetVertexBuffer(0,vb,0,d.vbytes as u64),
                    29=>Command::SetIndexBuffer(ib,IndexFormat::Uint32,0,d.ibytes as u64),
                    30=>{slot+=1;Command::DrawIndexed(Span{start:0,end:d.ibytes/4},0,Span{start:0,end:1})}
                    _=>unreachable!()
                }
            }
            _=>unreachable!()
        };
        commands.push(cmd);
    }
    Ok(Frame{commands,bytes})

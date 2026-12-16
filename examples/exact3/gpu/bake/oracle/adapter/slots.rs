    let usage = shader.info.get_entry_point(index);
    let mut runtime=Vec::new();
    for (h,var) in shader.module.global_variables.iter() {
        let ty=&shader.module.types[var.ty].inner;
        if ty.needs_host_buffer_byte_size(&shader.module.types) {
            runtime.extend(match (ty,&var.binding) {
                (naga::TypeInner::BindingArray{..},_)=>[2,0,0],
                (_,Some(b))=>[(!usage[h].is_empty()) as u32,b.group,b.binding],
                _=>[0,0,0]
            });
        }
    }
    let input=entry.bindings.iter().flat_map(|b|[b.group,b.binding,b.kind.clone() as u32]).collect::<Vec<_>>();
    let mut result=vec![0;6+entry.bindings.len()+runtime.len()/3+2*mappings.len()];
    let code=crate::ffi::gb_slots(entry.stage.clone() as u32,mappings.len() as u32,&input,&runtime,&mut result).unwrap();
    match code {
        0=>(),
        1..=3=>{
            let kind=["buffer","texture","sampler"][code as usize-1];
            let n=result[0];
            return Err(format!("Metal {kind} slot {n} exceeds the available {n} slots"));
        }
        4=>return Err("runtime storage binding arrays are unsupported".into()),
        _=>unreachable!(),
    }
    let optional=|n:u32|u8::try_from(n).ok();
    let mut resources=msl::EntryPointResources{sizes_buffer:optional(result[0]),..Default::default()};
    let mut bindings=Vec::new();
    for (b,&n) in entry.bindings.iter().zip(&result[6..]) {
        let mut slot=MetalBindingSlot{group:b.group,binding:b.binding,stage:entry.stage,buffer:None,texture:None,sampler:None,binding_array_size:None};
        match n>>8 {
            0=>slot.buffer=Some(n as u8),
            1=>slot.texture=Some(n as u8),
            2=>slot.sampler=Some(n as u8),
            _=>unreachable!()
        }
        let target=msl::BindTarget{buffer:slot.buffer,texture:slot.texture,sampler:slot.sampler.map(msl::BindSamplerTarget::Resource),..Default::default()};
        resources.resources.insert(ResourceBinding{group:b.group,binding:b.binding},target);
        bindings.push(slot);
    }
    let start=6+bindings.len();
    let end=start+result[4] as usize;
    let stage=MetalStageSlots{
        entry_wgsl:entry.name.clone(), entry_msl:String::new(), stage:entry.stage, bindings,
        vertex_buffer_slots:result[start..end].iter().map(|&n|n as u8).collect(),
        sizes_buffer_slot:resources.sizes_buffer,
        sizes_buffer_fields:result[end..end+result[5] as usize].iter().copied().map(optional).collect(),
        needs_sizes_buffer:result[0]!=256, has_vertex_pulling:result[4]!=0,
        max_buffer_slot:result[1] as u8,max_texture_slot:result[2] as u8,max_sampler_slot:result[3] as u8,
        workgroup_size:shader.workgroup_sizes[index],
    };

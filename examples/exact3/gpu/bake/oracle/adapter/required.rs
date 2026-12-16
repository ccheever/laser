    let mut variant_keys=Vec::new();
    let mut fields=Vec::new();
    let mut names=Vec::new();
    for (i,variant) in metal_variants.iter().enumerate() {
        variant_keys.extend(variant.key.0);
        variant_keys.extend(variant.vertex_layouts_hash);
        let mut add=|kind:u32,text:&str| {
            fields.extend([i as u32,kind,names.len()as u32,text.len()as u32]);
            names.extend(text.as_bytes());
        };
        for slot in &variant.stages {add(slot.stage as u32,&slot.entry_wgsl);}
        for entry in &variant.reflection.entries {add(4+entry.stage as u32,&entry.name);}
    }
    for (key,digest,stage,name) in requested {
        let id=[key.0,digest].concat();
        match crate::ffi::gb_required(&variant_keys,&names,&fields,&id,stage as u32,name).unwrap() {
            0=>(),
            1=>{
                let mut text=vec![0;(160+3*name.len()).min(u32::MAX as usize)];
                let n=crate::ffi::gb_required_error(stage as u32,name,&mut text).unwrap();
                assert_ne!(n,u32::MAX);
                text.truncate(n as usize);
                return Err(String::from_utf8(text).unwrap());
            }
            _=>unreachable!("a variant for each recorded layout"),
        }
    }

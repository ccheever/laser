fn spec(table:&serde_json::Value,family:u32)->Vec<u32>{
    let ascii=table["magic_ascii"].as_str().unwrap().as_bytes();
    let mut args=table["magic_bytes"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8 as u32).collect::<Vec<_>>();
    args.push(u32::from_le_bytes(ascii.try_into().unwrap()));
    let keys=match family {
        0=>"tail_magic_le flags.rtl decorations.underline decorations.line_through min_version max_version header.base_bytes line.bytes run.v1_bytes run.v3_bytes glyph.v1_bytes glyph.v2_bytes magic_le",
        1=>"version max_layers flags.inset header.bytes layer.bytes",
        _=>"version header.bytes max_anims max_stops max_direction max_fill_mode press_flags.has_opacity press_flags.opacity_absolute press_flags.has_scale press_flags.has_bg anim_flags.has_enter anim_flags.has_exit entry_flags.infinite entry_flags.paused prop_mask.opacity prop_mask.translate prop_mask.scale prop_mask.rotate prop_mask.background",
    };
    for key in keys.split_whitespace(){
        let v=key.split('.').fold(table,|v,k| &v[k]);
        args.push(v.as_u64().unwrap() as u32)
    }
    let sections=match family {
        0=>{
            let versions=table["versions"].as_array().unwrap();
            args.push(versions.len() as u32);
            args.extend(versions.iter().map(|v|v.as_u64().unwrap() as u16 as u32));
            "header line run glyph"
        }
        1=>"header layer",
        _=>{
            let names=["linear","ease","ease_in","ease_out","ease_in_out","cubic_bezier"];
            for easing in table["easing_kinds"].as_array().unwrap(){
                args.push(names.iter().position(|name|easing==name).unwrap_or(6) as u32)
            }
            "header"
        }
    };
    for k in sections.split_whitespace(){
        let fields=table[k]["fields"].as_array().unwrap();
        args.push(fields.len() as u32);
        for f in fields {
            let tag=match f[1].as_str().unwrap(){"u8"=>1,"u16"=>2,"utf8"=>3,"u8[4]"=>4,"u32"=>5,"f32"=>6,_=>0};
            args.push(tag|((f[2].as_u64().unwrap_or(1) as u16 as u32)<<8))
        }
    }
    args
}

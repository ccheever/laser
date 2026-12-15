    #[cfg(debug_assertions)]
    if device.seed_bypass_indirect_clamp {return Ok(None);}
    let mut reply=[0;3];
    let cap=transfers.indirect_scratch.last().map_or(0,|b|b.length());
    let plan=gm_resources::gm_resources_reserve(draw_count as u64,transfers.indirect_cursor as u64,cap as u64,&mut reply).unwrap();
    match plan {
        0=>return Ok(None),
        1=>(),
        2=>{
            let buf=device.indirect.acquire(&device.raw,reply[0] as usize,&mut device.count)?;
            transfers.indirect_scratch.push(buf);
        }
        3=>return Err("Metal indirect scratch size overflow".into()),
        _=>unreachable!(),
    }
    let buf_index=transfers.indirect_scratch.len()-1;
    let base_offset=reply[1] as usize;
    transfers.indirect_cursor=reply[2] as usize;

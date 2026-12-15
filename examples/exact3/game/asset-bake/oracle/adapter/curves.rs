            let input=Accessor::read(json,bin,s.get("input").index().map_err(model_fault)?).map_err(model_fault)?;
            let mut state=[0u32;2];
            let mut raw=vec![];
            loop{
                let c=ab_bridge::ab_curve_keys(&input.d,&output.d,bin,track as u32,interpolation,&ticks,&mut state,&mut raw).unwrap();
                let i=state[1];
                match c{
                    0=>break,
                    254=>raw.resize(state[0]as usize,0),
                    1=>return Err(no("A-model-keys",&location,"output kind or count differs from its sampler")),
                    2=>return Err(no("A-model-cubic-sign",&format!("{location}.keys[{i}] to keys[{}]",i+1),"export with continuous quaternion signs, or add a key between")),
                    c if c>=100=>return Err(model_fault(crate::gltf_document::MESSAGES[(c-100)as usize])),
                    _=>return Err(no("A-model-keys",&format!("{location}.keys[{i}]"),crate::gltf_document::MESSAGES[c as usize])),
                }
            }
            let keys=raw.chunks_exact(14).map(unpack_key).collect::<Vec<_>>();
            #[cfg(debug_assertions)]
            {
                budget.allocated += keys.capacity() * std::mem::size_of::<CurveKey>();
            }

        let indices=runs.iter().map(|r|r.ix as u32).collect::<Vec<_>>();
        let depths=runs.iter().map(|r|r.depth as u32).collect::<Vec<_>>();
        let counts=runs.iter().map(|r|r.splices.len() as u32).collect::<Vec<_>>();
        let all=runs.iter().flat_map(|r|r.splices.iter());
        let slices=all.clone().flat_map(|(a,b,p)|[*a as u32,*b as u32,p.len() as u32]).collect::<Vec<_>>();
        let fresh=all.flat_map(|(_,_,p)|p.iter().map(|item|matches!(item,Slot::Created(_)) as u8)).collect::<Vec<_>>();
        let mut spans=vec![0;slices.len()];
        let mut permutation=vec![0;slices.len()/3];
        let mut visits=vec![0;3*(runs.len()+fresh.len())];
        let size=ce_bindings::ce_projection_schedule(&indices,&depths,&counts,&slices,&fresh,
            &mut spans,&mut permutation,&mut visits).unwrap();
        if size==u32::MAX {return Ok(None);}
        let events=visits[..size as usize*3].chunks_exact(3).map(|e|{
            (e[0] as usize,e[2].checked_sub(1).map(|j|(e[1] as usize,j as usize)))
        }).collect::<Vec<_>>();

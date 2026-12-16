    let mut state=[0;5];
    let mut points=[k::PsCoords::default();12];
    let mut here=g.clone();
    let mut action=k::ps_walk_fan(piece.into(),v.into(),false,false,0,0,&[0;3],&mut state,&mut points).unwrap();
    while action!=0 && action&4==0 {
        if action&1!=0 { here=g.clone(); }
        let link=here.across(state[3] as u8,state[4] as u8);
        action=k::ps_walk_fan(piece.into(),v.into(),link.is_some(),link.as_ref().is_some_and(|a|a.part==part),
            link.as_ref().map_or(0,|a|a.piece.into()),link.as_ref().map_or(0,|a|a.edge.into()),
            &link.as_ref().map_or([0;3],|a|a.ghost.map(f32::to_bits)),&mut state,&mut points).unwrap();
        if action&2!=0 {
            here=r.part(link.unwrap().part,budget)?.ok_or(SourceError::Provenance{owner:r.owner()})?;
        }
    }
    Ok(points[..state[2] as usize].iter().map(|p|[p.x,p.y,p.z]).collect())

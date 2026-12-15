fn layer_loan(s:&Sheet)->(Vec<u32>,Vec<u8>){
    let mut data=vec![s.frames.len()as u32,s.tags.len()as u32,s.hitbox.is_some()as u32,s.lift.is_some()as u32];
    let mut names=vec![];
    for f in &s.frames{
        let start=names.len();
        names.extend(f.name.as_bytes());
        data.extend([start as u32,names.len()as u32,f.duration,f.cell,f.size[0],f.size[1],f.pivot[0]as u32,f.pivot[1]as u32]);
    }
    for t in &s.tags{
        let start=names.len();
        names.extend(t.name.as_bytes());
        data.extend([start as u32,names.len()as u32,t.from as u32,t.to as u32,t.direction as u32]);
    }
    if let Some(v)=&s.hitbox{data.extend(v.iter().flatten().map(|x|*x as u32));}
    if let Some(v)=&s.lift{data.extend(v.iter().map(|x|*x as u32));}
    (data,names)
}

fn join(target:&mut Sheet,next:Sheet)->Result<(),String>{
    let (x,xs)=layer_loan(target);
    let (y,ys)=layer_loan(&next);
    let mut state=[0;2];
    let status=ab_bridge::ab_join_layers(&x,&y,&xs,&ys,&mut state).unwrap();
    let i=state[0]as usize;
    match status{
        0=>{
            if state[1]&1!=0{target.hitbox=next.hitbox;}
            if state[1]&2!=0{target.lift=next.lift;}
            Ok(())
        },
        1=>Err(format!("frame {i}: layers have different frame counts")),
        2=>Err(format!("frame {i} ({} / {}): layers must share names, durations, source sizes, pivots and catalogue cells",
            target.frames[i].name,next.frames[i].name)),
        3=>{
            let tag=target.tags.get(i).or_else(||next.tags.get(i)).unwrap();
            Err(format!("tag {} at frame {}: layers have different playback ranges or directions",tag.name,tag.from))
        },
        4=>Err(format!("frame {i}: layers disagree on hitbox")),
        5=>Err(format!("frame {i}: layers disagree on lift")),
        _=>unreachable!()
    }
}

    let offsets: Vec<u32> = tables.items.iter().flat_map(|i| {
        let id=i.node.node;
        let (sx,sy)=offset(id);
        [id,sx.to_bits(),sy.to_bits()]
    }).collect();
    for i in &tables.items {
        let id=i.node.node;
        let clip=scene.row::<exact_scene::ClipRect>(id).map(|(r,_)|
            [r.x.to_bits(),r.y.to_bits(),r.width.to_bits(),r.height.to_bits()]);
        for pair in held.probes(id,&offsets,clip.as_ref().map_or(&[][..],|x| x.as_slice())).chunks_exact(2) {
            let px=f32::from_bits(pair[0]);
            let py=f32::from_bits(pair[1]);
            points.push(json!([px,py,scene.hit(px,py,&offset)]));
        }
    }

    for &id in &ids {
        let clip=scene.row::<exact_scene::ClipRect>(id).map(|(r,_)|
            [r.x.to_bits(),r.y.to_bits(),r.width.to_bits(),r.height.to_bits()]);
        for pair in held.probes(id,&offsets,clip.as_ref().map_or(&[][..],|x| x.as_slice())).chunks_exact(2) {
            let hit=snapshot::k::apple_snapshot_hit(&held.shot.rows,&held.shot.geom,&offsets,
                &sides,&paint,pair[0],pair[1],&mut path).unwrap();
            assert!(hit>=-1);
            points.push(json!([f32::from_bits(pair[0]),f32::from_bits(pair[1]),u32::try_from(hit).ok()]));
        }
    }

    for &id in &ids {
        let clip=scene.row::<exact_scene::ClipRect>(id).map(|(r,_)|
            [r.x.to_bits(),r.y.to_bits(),r.width.to_bits(),r.height.to_bits()]);
        for pair in held.probes(id,&offsets,clip.as_ref().map_or(&[][..],|x| x.as_slice())).chunks_exact(2) {
            let hit=snapshot::k::apple_snapshot_hit(&held.shot.rows,&held.shot.geom,&offsets,
                &sides,&paint,pair[0],pair[1],&mut path).unwrap();
            assert!(hit>=-1);
            points.extend([i64::from(pair[0]),i64::from(pair[1]),hit]);
        }
    }

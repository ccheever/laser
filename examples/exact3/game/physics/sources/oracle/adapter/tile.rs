    for part in 0..2 {
        let mut pick=[0;18];
        k::ps_tile(face.into(),part,&mut pick).unwrap();
        let point=|n:u32|g.vertex(0,n as u8).unwrap();
        let mut tri=Triangle {
            points:std::array::from_fn(|i|point(pick[i*6])),
            features:[FACE;7],
            neighbors:[None;3],
            fans:Default::default(),
        };
        for (i,row) in pick.chunks_exact(6).enumerate(){
            tri.features[i]=g.feature(0,Feature::Vertex(row[0] as u8)).unwrap();
            if row[1]!=255 {
                tri.features[i+3]=g.feature(0,Feature::Edge(row[1] as u8)).unwrap();
                tri.neighbors[i]=Some(point(row[2]));
            }
            if tri.features[i].exposed { tri.fans[i].extend(row[3..].iter().copied().map(point)); }
        }
        bag.push(tri);
    }

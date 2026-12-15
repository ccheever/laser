        let pic_name=picture.name();
        let records=made_variants.iter().flat_map(|(e,m)|[*e as u64,m.digest,m.record.len()as u64]).collect::<Vec<_>>();
        let mut group=[0;14];
        let mut key=vec![0;2*made_variants.len()];
        let mut trailer=vec![0;4*made_variants.len().saturating_sub(1)];
        let n=ab_bridge::ab_variants(pic_name.as_bytes(),&records,failed,&mut key,&mut trailer,&mut group).unwrap();
        if n==0{continue;}
        let settings=Settings{group:Some(String::from_utf8(group[..n as usize].to_vec()).unwrap()),..Settings::default()};
        picture_keys.push(key);
        let mut loans=made_variants.into_iter();
        held.push((pic_name,Kind::ModelPicture,settings,loans.next().unwrap().1));
        raw.extend(trailer);
        extra_records.extend(loans.map(|(_,m)|(m.digest,m.record)));
    }

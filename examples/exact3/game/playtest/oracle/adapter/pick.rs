        let (w,h)=(scene.width,scene.height);
        let invalid=||PlaytestError::InitFailed(diagnostic(30,&[w.into(),h.into()],"",""));
        let size=pt::idp_size(w,h,0,0,u32::MAX.into(),false).unwrap();
        if size.status==1{return Err(invalid());}
        let mut draws=Vec::new();
        for item in &scene.items{
            let vertices:Vec<_>=item.vertices.iter().flat_map(|v|v.position.into_iter().chain(v.uv)).collect();
            let matrix=item.mvp.as_flattened();
            let (mask,alpha)=match &item.alpha_mask{
                Some(m)=>(pt::IdpMask{w:m.width,h:m.height,cutoff:m.cutoff.into()},m.alpha.as_slice()),
                None=>(pt::IdpMask::default(),&[][..])
            };
            let code=pt::idp_validate(item.id,&vertices,matrix,&item.indices,mask,alpha.len() as u64,u64::MAX,item.alpha_mask.is_some()).unwrap();
            if code!=0{
                return Err(PlaytestError::InitFailed(diagnostic(30+code,&[item.id.into()],"","")));
            }
            draws.push((item,vertices,matrix,mask,alpha));
        }
        let mut rgba=vec![0;usize::try_from(size.packed).map_err(|_|invalid())?];
        let mut depth=vec![0.;rgba.len()/4];
        for (item,vertices,matrix,mask,alpha) in draws{
            pt::idp_rasterize_geometry_id(w,h,item.id,&vertices,matrix,&item.indices,mask,alpha,&mut depth,&mut rgba).unwrap();
        }
        if !pt::pt_pick(x,y,w,h).unwrap(){
            return Err(PlaytestError::InputRefused(diagnostic(18,&[x.into(),y.into(),w.into(),h.into()],"","")));
        }
        let id=pt::idp_pick(&rgba,&[],&[],w,h,x,y).unwrap() as u32;
        let hit=table.get(id);
        let rows=hit.map(|r|[r.id,r.opaque as u32,0,0]);
        let mut index=[0;768];
        if hit.is_some(){pt::idp_index(&mut index,0,id,0).unwrap();}
        let result=pt::idp_pick(&rgba,rows.as_ref().map_or(&[][..],|r|r.as_slice()),&index,w,h,x,y).unwrap();
        let code=(result>>32) as u32;
        if code!=0{return Err(PlaytestError::InitFailed(diagnostic(33+code,&[id.into()],"","")));}
        Ok(PixelPickReport{x,y,id:hit.map(|r|r.id),owner:hit.map(|r|r.owner.clone()),
            producer:hit.map(|r|r.producer.clone()),opaque:hit.map(|r|r.opaque)})
    }

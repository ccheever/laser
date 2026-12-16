        let kind=match region.kind {
            RegionKind::When=>0,
            RegionKind::Match=>1,
            RegionKind::Each=>2,
        };
        let key=if region.kind==RegionKind::Each {
            crate::resource::key_expr(plan,region.key,&scope.with(Some(v.clone()),x.clone(),false))?
        } else {String::new()};
        let a=arms.first().and_then(Option::as_deref);
        let b=arms.get(1).and_then(Option::as_deref);
        let flags=joined as u32|((indexed as u32)<<1)|((membership.omit_empty as u32)<<2)
            |((a.is_some() as u32)<<3)|((b.is_some() as u32)<<4);
        let mut dst=vec![0;512];
        loop {
            let n=crate::web_k::web_bindings_member_region(kind,flags,id.try_into().unwrap(),
                subject.as_bytes(),v.as_bytes(),x.as_deref().unwrap_or_default().as_bytes(),key.as_bytes(),
                a.unwrap_or_default().as_bytes(),b.unwrap_or_default().as_bytes(),&mut dst).unwrap();
            if n == -1 {dst.resize(crate::web_k::next_capacity(dst.len()).expect("binding output exceeds K slice length"),0);continue}
            dst.truncate(n.try_into().unwrap());
            rows.push(String::from_utf8(dst).unwrap());
            break
        }

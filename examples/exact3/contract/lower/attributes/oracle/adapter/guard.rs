        let module = native::is_module_tag(tag);
        let svg_tag=svg::is_element(tag);
        let only=svg::svg_only_prop(&a.name);
        let hint=if only{lint::react_native(&a.name).unwrap_or_default()}else{Default::default()};
        let (kind,bits)=match &a.value{Expr::Number(n,_)=>(4,n.to_bits()),_=>(0,0)};
        let text=control.unwrap_or("");
        let mut dst=vec![0;tag.len()+a.name.len()+text.len()+hint.len()+512];
        let r=cl_ffi::cl_attrs_validate(tag.as_bytes(),a.name.as_bytes(),text.as_bytes(),control.is_some(),
            module,svg_tag,only,hint.as_bytes(),kind,bits,&mut dst).unwrap();
        assert_ne!(r,u64::MAX);
        if r!=0{return Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}

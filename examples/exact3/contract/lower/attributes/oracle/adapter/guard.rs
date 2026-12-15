        let module = native::is_module_tag(tag) && a.name!="sandbox";
        let svg_tag=svg::is_element(tag)||matches!(tag,"svg"|"text"|"tspan");
        let only=svg::svg_only_prop(&a.name);
        let hint=if only{lint::react_native(&a.name).unwrap_or_default()}else{Default::default()};
        let (kind,bits)=match &a.value{Expr::Number(n,_)=>(4,n.to_bits()),_=>(0,0)};
        let mut dst=vec![0;tag.len()+a.name.len()+hint.len()+512];
        let mut guard=|second|{
            let r=cl_ffi::cl_attrs_guard(tag.as_bytes(),a.name.as_bytes(),second,module,svg_tag,only,hint.as_bytes(),kind,bits,&mut dst).unwrap();
            if r==0{Ok(())}else{Err(crate::attribute_projection::error(&dst[..r as usize],a.span))}
        };
        guard(false)?;
        if let Some(why)=shorthands::text_box_trim_refusal(&a.name,tag,module)
            .or_else(||fields::placeholder_refusal(&a.name,tag,control)){
            return err("lower-attr-tag",why,a.span)
        }
        guard(true)?;

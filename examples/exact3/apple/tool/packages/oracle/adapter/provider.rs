        let folder=app.join("modules").join(slug);
        let s=super::schema::surface(&schema,id,&module,&stem,&access.names);
        let data=super::bridge::write(|dst|{
            if target==Target::Macos{
                super::bridge::ffi::at_macos(&s,dst)
            }else{
                super::bridge::ffi::at_packages_resolve(target as u8,&s,dst)
            }
        })?;
        let mut bindings=codegen::generate_swift6(&schema,"core","ExactModules")?.content;
        result.views|=data[0]!=0;
        result.calls|=data[1]!=0;
        let mut loan=&data[2..];
        for out in [&mut bindings,&mut result.bindings,&mut result.commands]{
            out.push_str(std::str::from_utf8(super::bridge::take(&mut loan)).unwrap());
        }
        let sources=super::bridge::take(&mut loan);
        // This buffer is a loan to the registry. Only K knows the row layout.
        result.operations.extend_from_slice(loan);
        let mut requested=Vec::new();
        super::bridge::field(&mut requested,id);
        let mut names=Vec::new();
        for v in schema.views.iter(){
            super::bridge::field(&mut names,&v.name);
        }
        provider_bytes(&mut requested,&names);
        for view in plan.views.iter(){
            super::bridge::field(&mut requested,plan.str(view.package));
            super::bridge::field(&mut requested,plan.str(view.tag));
        }
        let refusal=super::bridge::write(|dst|
            super::bridge::ffi::at_packages_requested(0,&requested,dst))?;
        if !refusal.is_empty(){
            return Err(String::from_utf8(refusal).map_err(|e|e.to_string())?);
        }

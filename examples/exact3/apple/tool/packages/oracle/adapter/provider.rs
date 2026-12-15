        let folder=app.join("modules").join(slug);
        let s=super::schema::surface(&schema,id,&module,&stem,&access.names);
        let data=super::bridge::write(|dst|{
            if target==Target::Macos{
                super::bridge::ffi::at_macos(&s,dst)
            }else{
                super::bridge::ffi::at_packages_resolve(target as u8,&s,dst)
            }
        });
        let mut bindings=codegen::generate_swift6(&schema,"core","ExactModules")?.content;
        result.views|=data[0]!=0;
        result.calls|=data[1]!=0;
        let mut loan=&data[2..];
        for out in [&mut bindings,&mut result.bindings,&mut result.commands]{
            out.push_str(std::str::from_utf8(super::bridge::take(&mut loan)).unwrap());
        }
        let sources=super::bridge::strings(super::bridge::take(&mut loan))
            .iter().map(|s|folder.join(s)).collect();
        for row in super::bridge::strings(loan).chunks_exact(4){
            result.operations.push(super::calls::Operation{
                key:row[0].clone(),module:row[1].clone(),name:row[2].clone(),grants:row[3].clone()
            });
        }

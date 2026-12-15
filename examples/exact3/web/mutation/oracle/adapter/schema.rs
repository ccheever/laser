        {
            let bindings:Vec<_>=plan.view_bindings().filter(|b|b.kind==exact_plan::BindingKind::Style)
                .map(|b|b.id as u32).collect();
            let mut bytes=String::new();
            let css:Vec<_>=crate::projection::STYLES.iter().map(|(id,name,_)|{
                let start=bytes.len().try_into().unwrap();
                bytes.push_str(name);
                k::WebMutationStyle{id:*id as u32,start,middle:start,end:bytes.len().try_into().unwrap(),
                    flag:crate::provenance::site_css(*id) as u32}
            }).collect();
            let mut raw=Vec::new();
            let mut tape=Vec::new();
            let mut sorted=Vec::new();
            js.push_str(&k::write(bytes.len()+16384,|dst|{
                raw.resize(dst.len(),0);
                tape.resize(dst.len(),0);
                sorted.resize(dst.len(),0);
                k::web_mutation_defaults(&css,bytes.as_bytes(),&bindings,plan.facts.transition_css.get() as u8,
                    &mut raw,&mut tape,&mut sorted,dst)
            })?);
        }

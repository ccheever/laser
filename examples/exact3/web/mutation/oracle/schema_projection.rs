        {
            use exact_kernel_style::{StyleId,StyleProps};
            let ids=[StyleId::Transition,StyleId::Animation,StyleId::ClipPath,StyleId::Filter,
                StyleId::Rotate,StyleId::BackdropFilter,StyleId::LocalInsetTop,StyleId::LocalInsetRight,
                StyleId::LocalInsetBottom,StyleId::LocalInsetLeft,StyleId::BackgroundImage].map(|s|s as u32);
            let bindings:Vec<_>=plan.view_bindings().filter(|b|b.kind==exact_plan::BindingKind::Style)
                .map(|b|b.id as u32).collect();
            let defaults=StyleProps::default();
            let mut bytes=String::new();
            let rows:Vec<_>=StyleId::ALL.into_iter().map(|id|{
                let start=bytes.len().try_into().unwrap();
                bytes.push_str(id.name());
                let middle=bytes.len().try_into().unwrap();
                exact_kernel_style::row_json::row_json(id,defaults.get(id),&mut bytes);
                k::WebMutationStyle{id:id as u32,start,middle,end:bytes.len().try_into().unwrap(),flag:id.inherited() as u32}
            }).collect();
            let css:Vec<_>=crate::projection::STYLES.iter().map(|(id,name,_)|{
                let start=bytes.len().try_into().unwrap();
                bytes.push_str(name);
                k::WebMutationStyle{id:*id as u32,start,middle:start,end:bytes.len().try_into().unwrap(),
                    flag:crate::provenance::site_css(*id) as u32}
            }).collect();
            let mut raw=Vec::new();
            let mut tape=Vec::new();
            let mut sorted=Vec::new();
            js.push_str(&k::write(bytes.len()+rows.len()*24+64,|dst|{
                raw.resize(dst.len(),0);
                tape.resize(dst.len(),0);
                sorted.resize(dst.len(),0);
                k::web_mutation_schema(&rows,&css,bytes.as_bytes(),&ids,&bindings,plan.facts.transition_css.get() as u8,
                    &mut raw,&mut tape,&mut sorted,dst)
            })?);
        }

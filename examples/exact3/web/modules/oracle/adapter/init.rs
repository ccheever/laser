        let (grants,ends)=crate::kw::table(grant_lines(manifest));
        let mut meta=[0;2];
        assert_eq!(crate::kw::k::web_modules_grants(&grants,&ends,&[],&[],&[],&[],&mut meta,&mut []).unwrap(),0);
        let reached=meta[0]!=0 && crate::commands::reaches_command(plan,"copyText");
        let shadowed=reached && plan.modules.iter().any(|m|plan.str(plan.sources[m.source.0 as usize].name)=="copyText");
        let choice=crate::kw::k::web_modules_init(plan.modules.len().try_into().unwrap(),plan.views.len().try_into().unwrap(),
            plan.module_events.len().try_into().unwrap(),has_native_views,meta[0]!=0,reached,shadowed,app_web_entry(app).is_some()).unwrap();
        if choice==0{return Ok(())}
        let copy_text=choice==2;

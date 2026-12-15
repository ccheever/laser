    let fragment = census.fragment.is_some();
    let clock = clock::requirement(plan,snapshot);
    let commands = crate::commands::selected(plan);
    let unsupported_surface = plan.view_nodes().find_map(|(id,n)| {
        let drawing = n.surface.is_some() && plan.facts.drawings.admits(plan,&n);
        let world = n.surface.is_some() && plan.facts.worlds.admits(plan,&n);
        k::web_census_surface(n.surface.is_some(),snapshot,fragment,drawing,world).unwrap().then_some(id)
    });
    let unsupported_resource = plan.resources.iter().any(|r| {
        k::web_census_resource(crate::resource::sources::platform(plan,r),
            crate::world::resource(plan,r),crate::modules::resource(plan,r),
            crate::app_data::esm::resource(plan,r),
            plan.fetches.iter().any(|f| plan.str(plan.sources[f.source.0 as usize].name) == plan.str(r.source))
        ).unwrap()
    });
    let decisions = k::web_census_admit(snapshot,fragment,census.embed.is_some(),live,style_candidate,
        commands.root_font,commands.scheme,unsupported_resource,clock.is_some(),!plan.sequences.is_empty(),
        !plan.module_events.is_empty(),plan.facts.modules.enabled(),unsupported_surface.is_some(),
        !plan.faces.is_empty(),!plan.keyframes.is_empty(),crate::routes::enabled(plan)).unwrap();
    if decisions & 512 != 0 {
        admit_static(plan,map,app,census)?;
    }
    for index in 0..9 {
        if decisions & (1 << index) == 0 { continue; }
        let source = match index {
            2 => plan.resources.first().map(|r| Source::Declaration(plan.str(r.name))),
            6 => unsupported_surface.map(Source::Node),
            _ => None,
        };
        let mut buf = [0;128];
        let n = k::web_census_requirement(index,clock.unwrap_or_default().as_bytes(),&mut buf).unwrap();
        let d = reject(&census_text(&buf,n),source,map,app);
        census.refusals.insert(("plan:requirement".into(),d.message.clone(),None),d);
    }
    if decisions & 1024 != 0 {
        crate::routes::admit(plan)
    } else {
        crate::url_inputs::admit(plan,map,app,snapshot)
    }

// Materialize the borrowed Rust service handles for a fresh K evaluation job.
// The only inputs retained by the temporary builder are from this generation.
fn evaluate<'a,T>(
    checked:&Checked<'_>, flags:Vec<u32>,
    expression:impl Fn(usize,u64)->&'a contract_syntax::Expr,
    make_item:impl Fn(usize,Code,Option<Code>)->T, span:impl Fn(usize)->Span,
)->Result<Option<(Plan,Vec<T>)>,Vec<LowerError>>{
    let file=checked.file;
    let ex=&checked.expanded;
    let root=&ex.root;
    let mut preset=[0;12];
    let mut shared=vec![];
    let mut names=Vec::new();
    let mut ends=Vec::new();
    loop {
        let req=cl_ffi::cl_expr_eval_begin(u32::try_from(flags.len()).expect("projection exceeds u32"),u32::try_from(file.fns.len()).expect("projection exceeds u32"),
            u32::try_from(shared.len()).expect("projection exceeds u32"),&mut preset).unwrap();
        match req>>32 {
            3=>return Ok(None),
            2=>break,
            1=>{
                if ends.is_empty(){
                    for f in &file.fns {
                        names.extend_from_slice(f.name.as_bytes());
                        ends.push(u32::try_from(names.len()).unwrap());
                    }
                }
                let is_fn=|name:&str|cl_ffi::cl_expr_eval_named(&names,&ends,name.as_bytes()).unwrap();
                let body=&file.fns[req as u32 as usize].body;
                shared.push(contract_syntax::share_calls(body,&is_fn));
            }
            _=>panic!("invalid job setup")
        }
    }
    let mut l = Lowerer {
        authored_choices: None,
        b: PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST, cl_ffi::cl_compiler_identity().unwrap()),
        window_margin_themes: std::cell::OnceCell::new(),
        margin_values: &file.names.margin_values,
        theme: Default::default(),
        inherited_dials: Default::default(),
        sites: None,
        text_styles: None,
        origin: None,
        types: &checked.types,
        sharing: sharing::Sharing::new(ex),
        root,
        reveal_view: &root.view,
        canvas_targets: Default::default(),
        ty_ids: Default::default(),
        slots: Default::default(),
        derives: Default::default(),
        static_data_derives: Default::default(),
        in_early_root_slot_init: preset[4]!=0,
        resources: Default::default(),
        mutations: Default::default(),
        mutation_slots: Default::default(),
        slot_names: root_names::slots(root),
        action_names: root_names::first(root.actions.iter().map(|a| a.name.as_str())),
        mutation_names: root_names::first(root.mutations.iter().map(|m| m.name.as_str())),
        source_params: Default::default(),
        source_secrets: Default::default(),
        actions: Default::default(),
        styles: Default::default(),
        omitted_styles: Default::default(),
        decorations: Default::default(),
        decoration_scopes: Default::default(),
        atoms: Default::default(),
        atom_scopes: Default::default(),
        keyframes: Default::default(),
        fns: file
            .fns
            .iter()
            .zip(&shared)
            .map(|(f, body)| (f.name.as_str(), (f, body)))
            .collect(),
        fn_budget: crate::expr::FnBudget::default(),
        svg_depth: preset[6] as _,
        in_dl_group: preset[7]!=0,
        element_children: preset[8]!=0,
        row_depth: preset[9] as _,
        parent_positioned: preset[1]!=0,
        site_parent: None,
        site_slot_hosts: Default::default(),
        parent_bounded_column: preset[10]!=0,
        parent_stacks: preset[2]!=0,
        parent_horizontal_flex: Some(preset[3]!=0),
        button_context: None,
        menu_parent: None,
        nav_place: Default::default(),
        declared_routes: routes::DeclaredRoutesMeta::from_file(file),
        route_entry_var: None,
        route_arm_name: None,
        host_transforms: Default::default(),
        inherited_styles: Default::default(),
        arm_scopes: Default::default(),
        declaration_arms: Default::default(),
        carried_rows: &[],
        font_stacks: Default::default(),
        declared_fonts: Default::default(),
        font_files: Default::default(),
        fixed: Default::default(),
        errors: Default::default(),
        locale: None,
        sets_locale: preset[5]!=0,
        format: None,
        texts_used: Default::default(),
        profile: [Profile::Web, Profile::Terminal][preset[0] as usize],
        control_parts: Default::default(),
        library_buttons: Default::default(),
        part_names: Default::default(),
        library_nodes: Default::default(),
        components: components::Compiled::default(),
        cx: crate::cx::LowerCx::default(),
    };

    let declared=l.declare_shapes(file);
    match cl_ffi::cl_expr_eval_reply(2,declared.is_ok()).unwrap()>>32 {
        1=>{},
        6=>return Err(vec![declared.unwrap_err()]),
        _=>panic!("invalid declaration reply")
    }
    let mut cursor = [0;5];
    let mut items = vec![0;flags.len()*3];
    let mut failed = vec![0;flags.len()];
    let mut codes = Vec::new();
    let mut errors = Vec::new();
    let (mut reply, mut value) = (0,0);
    let scope = Scope::default();
    loop {
        let request=cl_ffi::cl_compile_assert_plan(&flags,&mut cursor,&mut items,&mut failed,
            reply,value,l.locale.is_some(),matches!(l.format,Some(Some(_)))).unwrap();
        let row=request as u32 as usize;
        match request>>32 {
            side @ (1 | 2) => {
                let expr=expression(row,side);
                match l.expr_code(expr,&scope,0) {
                    Ok(code)=>{
                        value=u32::try_from(codes.len()).unwrap();
                        codes.push(code);
                        reply=1;
                    }
                    Err(e)=>{
                        value=u32::try_from(errors.len()).unwrap();
                        errors.push(e);
                        reply=2;
                    }
                }
            }
            3 => {
                let baked=l.bake_texts();
                match cl_ffi::cl_expr_eval_reply(3,baked.is_ok()).unwrap()>>32 {
                    4=>break,
                    6=>return Err(vec![baked.unwrap_err()]),
                    _=>panic!("invalid bake reply")
                }
            }
            4 => break,
            5 => return Err(failed[..cursor[4] as usize].iter().map(|&id|errors[id as usize].clone()).collect()),
            6 => return Ok(None),
            _ => panic!("invalid evaluation projection"),
        }
    }
    let items=items[..cursor[3] as usize*3].chunks_exact(3)
        .map(|item|make_item(item[0] as usize,codes[item[1] as usize],codes.get(item[2] as usize).copied())).collect();
    let plan=l.b.finish();
    let end=cl_ffi::cl_expr_eval_reply(4,plan.is_ok()).unwrap();
    match end>>32 {
        5=>Ok(Some((plan.unwrap(),items))),
        8=>Err(vec![LowerError{id:"lower-invalid-plan",message:format!("{:?}",plan.err().unwrap()),span:span(end as u32 as usize)}]),
        _=>panic!("invalid finish reply")
    }
}

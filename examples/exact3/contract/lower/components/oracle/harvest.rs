
#[test]
fn components_oracle() {
    use std::io::Write;
    let mut file = std::fs::File::create(std::env::var_os("CL_VECTORS").unwrap()).unwrap();
    derive_cases(&mut file);
    context_cases(&mut file);
    call_cases(&mut file);
    region_cases(&mut file);
    policy_cases(&mut file);
    graph_cases(&mut file);
    view_cases(&mut file);
    style_cases(&mut file);
    for base in ["", "Badge", "Écran", "Badge$pop"] {
        for flags in 0..4 {
            let key = ContextKey { popover_child: flags & 2 != 0, a11y_merged: flags & 1 != 0 };
            writeln!(file,"name\t{flags}\t{base}\t{}",key.def_name(base)).unwrap();
        }
    }
    for components in [8,64] {
        for (calls, reps) in [(1,1),(2,1),(2,2)] {
            let w = admission_work(components,calls,reps);
            admission_case(&mut file,&workload(components,calls),reps);
            writeln!(file,"work\t{components}\t{calls}\t{reps}\t{}\t{}\t{}",w.walks,w.nodes,w.foldings).unwrap();
        }
    }
    let no_design = CHOOSING.split("color=").next().unwrap().to_owned() +
        "margin-top=(on ? \"gap.big\" : \"4px\")\n";
    let fonts = "font \"Bundled\"\n  400 = \"assets/fixture.ttf\"\n";
    let once = format!("{fonts}component App\n  view\n    column\n      Badge(weight=400)\n      Other()\ncomponent Badge\n  props\n    weight: number\n  view\n    text \"Badge\" font-weight=weight\ncomponent Other\n  view\n    text \"Other\"\n");
    let shared = once.replace("      Other()\n","      Badge(weight=700)\n");
    for (id, source, design) in [
        (0, CHOOSING, Some(CHOOSING_DESIGN)),
        (1, no_design.as_str(), None),
        (2, once.as_str(), Some(CHOOSING_DESIGN)),
        (3, shared.as_str(), Some(CHOOSING_DESIGN)),
    ] {
        let input = designed(source, design);
        let mut cx = crate::cx::LowerCx::default();
        let other = designed("component App\n  view\n    text \"x\"\n",Some(OTHER_DESIGN));
        for repeated in [false,true] {
            if repeated {
                crate::theme::bind_axes(&mut cx, &other);
                let _scope = crate::theme::lint_scope(&mut cx,&other);
            }
            let (names,w) = kept(&input);
            admission_case(&mut file,&input,1);
            writeln!(file,"design\t{id}\t{}\t{}\t{}\t{}\t{}",u32::from(repeated),names.join(","),w.walks,w.nodes,w.foldings).unwrap();
        }
    }
}

fn admission_case(out:&mut std::fs::File,input:&contract_syntax::File,reps:usize) {
    use std::io::Write;
    let checked=contract_types::check(input,crate::is_module_tag).unwrap();
    let (rows,spans,expanded,nodes)=admission_inputs(input,&checked.types,&checked.expanded,false,|_,_,_,_|true);
    let mut work=AdmissionWork::default();
    let mut kept=Vec::new();
    for _ in 0..reps {
        let prepared=prepare(&checked,false,&mut work);
        kept=input.components.iter().skip(1).map(|c|u32::from(prepared.as_ref().is_some_and(|p|
            p.defs.contains_key(&(c.name.clone(),ContextKey::default()))))).collect();
    }
    writeln!(out,"admit\t{}\t{}\t{}\t{nodes}\t{reps}\t{}\t{},{},{}",words(&rows),words(&spans),words(&expanded),words(&kept),work.walks,work.nodes,work.foldings).unwrap();
}

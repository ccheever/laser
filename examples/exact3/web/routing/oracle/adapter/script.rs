    let prefix=prelude(plan,page.covered,split::active(plan,census));
    let mut js=k::write("stateless",prefix.len()+1024,|dst| k::web_routing_stateless(
        crate::expr::SCRIPT_START.as_bytes(),prefix.as_bytes(),expanded(plan) as u8,dst)).unwrap();
    let each=plan.regions.iter().any(|r|r.kind==exact_plan::RegionKind::Each);
    let template=select_template(crate::resource::RUNTIME,"reask",true);
    let runtime=k::write("runtime",template.len(),|dst| k::web_routing_patch_runtime(
        template.as_bytes(),each as u8,dst)).map_err(|_|"route script runtime")?;

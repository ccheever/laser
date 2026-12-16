#[doc(hidden)]
pub fn typecheck_caltrain_canvas_inputs(compiler: &Path) -> Result<()> {
    let app=root().join("apps/caltrain");
    let (plan,map)=contract::compile_path_mapped(&app.join("app.contract"))
        .map_err(|error|Failure::Compile(Box::new(error)))?;
    let (canvas,_)=resident::admit(&plan,&map,&app,&app,Some(compiler))?;
    let kind=ResidentKind::for_plan(&plan.encode(),!canvas.drawers.is_empty())?;
    let config=Configuration::for_plan(&plan);
    let result=|mask,u:&str,v:&str|->Result<()> {
        let message=canvas_bytes(|dst|crate::ffi::at_canvas_typecheck(kind.draws(),
            config.seek_clock,mask,u.as_bytes(),v.as_bytes(),dst));
        if message.is_empty() {Ok(())} else {Err(message.into())}
    };
    result(0,"","")?;
    let (manifest,_)=write_shim(&app,compiler,kind,canvas.has_undrawn)?;
    let mut failed=0;
    let mut messages=[String::new(),String::new()];
    for (i,label) in ["clockless","seek clock"].into_iter().enumerate() {
        let mut row=config;
        row.seek_clock=i!=0;
        let mut args=cargo_args(&["check"],catalogue::target(true),compiler,&manifest,
            &row.rust_flags(kind,true))?;
        let command=catalogue::device_cargo(&root(),compiler,&mut args)?;
        match catalogue::run_recipe_command(&root(),command,"cargo",&args) {
            Ok(_)=>eprintln!("Caltrain {label} type-check passed"),
            Err(e)=>{failed|=1<<i;messages[i]=e.to_string();}
        }
    }
    result(failed,&messages[0],&messages[1])
}

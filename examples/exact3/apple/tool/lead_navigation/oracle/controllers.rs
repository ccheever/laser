extern crate alloc;
mod tables;
mod views;
impl Simulator {
    fn start(&self,p:&Product,argv:&[&str])->Result<()> {
        emit(json!(["launch",p.bundle,argv]));
        Ok(())
    }
    fn install(&self,p:&Product)->Result<()>{
        emit(json!(["install",p.bundle]));
        Ok(())
    }
    fn documents(&self,p:&Product)->Result<PathBuf>{Ok(p.bundle.clone())}
}
fn read_navigation(device:&mut Simulator,product:&Product,arguments:&[&str])->Result<()>{
    // LAUNCH
    Ok(())
}
fn project(){
    use exact_apple_tool::selection;
    // NAV PLAN
    let v=views::project(&p);
    let kinds=["Image","Button","Scroll","image","Checkbox","Field"];
    emit(json!(["plan",{
        "nodes":v.nodes,"bindings":v.bindings,"events":v.events,"derives":v.derives,
        "spans":v.spans,"text":v.text,"code":&p.code[..],"router":p.router.is_some(),
        "chrome":selection::navigation_chrome(&p),"hrefs":selection::hrefs(&p),
        "viewport":selection::viewport(&p),"kinds":kinds,"matches":kinds.map(|k|selection::native(&p,k))
    }]));
    // HELD PLAN
    let t=tables::Tables::new(&held);
    emit(json!(["held",t.p,t.text,&held.code[..],exact_core_plan::dialog_commands_required(&held)]));
    // TAB PLAN
    emit(json!(["tabs",p.routes.iter().map(|r|r.tab).collect::<Vec<_>>(),p.resources.len()]));
}
// CASES
fn main()->Result<()>{
    std::env::set_current_dir(std::env::var_os("NAV_SCRATCH").unwrap()).unwrap();
    project();
    held_dialog_press_uses_the_pressed_node()?;
    navigation_and_viewport_match_independent_uikit_controllers()?;
    cover_with_native_bar_counts_safe_area_once()?;
    selected_tab_content_matches_independent_uikit_stacks()?;
    pinned_heading_tracks_native_clearance()?;
    window_padding_tracks_insets_without_a_new_scene()?;
    scroll_action_reaches_adjusted_end()?;
    ignored_navigation_shards_cover_the_harness();
    Ok(())
}

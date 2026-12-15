use crate::{
    k,
    support::{option, Lower},
};
pub(crate) fn style(key: &str) -> Option<Lower> {
    option(k::cp_catalogue_terminal_style(key.as_bytes()).unwrap())
}
pub(crate) fn lookup(key: &str) -> Option<Lower> {
    option(k::cp_catalogue_terminal_lookup(key.as_bytes()).unwrap())
}
pub(crate) fn surface_fields_ok(
    p: &exact_plan::Plan,
    r: &exact_plan::ResourcesRow,
    project: Option<exact_core_data::terminal_surface::Project>,
) -> bool {
    let step = |reply| {
        k::cp_catalogue_surface_fields_ok(r.args.len, r.each.len, project.is_some(), reply).unwrap()
    };
    if step(0) != 2 {
        return false;
    }
    let v = project.unwrap()(p, r.ty, &Default::default());
    step(1 + u32::from(v.is_some())) == 1
}

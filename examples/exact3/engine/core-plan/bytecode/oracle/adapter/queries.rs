use crate::code::{call, Tables};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use exact_plan::{Code, Plan, StrId};
pub fn any_command(p: &Plan, mut pred: impl FnMut(&str, u64) -> bool) -> bool {
    let t = Tables::new(p);
    let mut cursor = 0;
    loop {
        let r = t.run(p, 23, 0, cursor);
        if !r.0 {
            return false;
        }
        cursor = r.1[0] as u32;
        let replies: Vec<_> = r.1[1..]
            .chunks_exact(2)
            .map(|pair| u8::from(pred(p.str(StrId(pair[0] as u32)), pair[1])))
            .collect();
        if crate::code::k::cp_command_replies(&replies).unwrap() == 1 {
            return true;
        }
    }
}
pub fn root_font_command_required(p: &Plan) -> bool {
    Tables::new(p).run(p, 23, 1, 0).0
}
pub fn dialog_commands_required(p: &Plan) -> bool {
    Tables::new(p).run(p, 23, 2, 0).0
}
pub fn haptic_commands_required(p: &Plan) -> bool {
    Tables::new(p).run(p, 23, 3, 0).0
}
pub fn list_seek_required(p: &Plan) -> bool {
    Tables::new(p).run(p, 23, 4, 0).0
}
pub fn needs_dialogs(p: &Plan) -> bool {
    call(p, 24).0
}
pub fn back_guards_required(p: &Plan) -> bool {
    call(p, 25).0
}
pub fn app_source_names(p: &Plan) -> impl Iterator<Item = &str> {
    call(p, 26).1.into_iter().map(|i| p.str(StrId(i as u32)))
}
pub fn app_sources(p: &Plan) -> Vec<String> {
    app_source_names(p).map(String::from).collect()
}
pub fn has_app_sources(p: &Plan) -> bool {
    Tables::new(p).run(p, 26, 0, 1).0
}
pub fn never_wakes(p: &Plan) -> bool {
    call(p, 27).0
}
pub fn surface_resource_reads(p: &Plan, codes: impl Iterator<Item = Code>) -> BTreeSet<String> {
    let mut t = Tables::new(p);
    t.codes(codes);
    t.run(p, 28, 0, 0)
        .1
        .into_iter()
        .map(|i| p.str(StrId(i as u32)).into())
        .collect()
}

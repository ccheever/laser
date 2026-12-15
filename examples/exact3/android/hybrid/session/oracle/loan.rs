use super::*;
pub(crate) fn colour(plan: &exact_plan::Plan, dynamic: bool, scopes: bool) -> Vec<u32> {
    let mut x = vec![
        dynamic as u32,
        scopes as u32,
        exact_core_link::plan_uses_colour_roles(plan) as u32,
    ];
    x.extend(
        plan.bindings
            .iter()
            .map(|b| ((b.kind as u32) << 16) | u32::from(b.id)),
    );
    x
}
pub(crate) fn carrier(engine: &core_engine::CoreEngine, ibc: &Option<Vec<u8>>) -> [u32; 3] {
    [
        cfg!(feature = "ibex-carrier") as u32,
        exact_core_plan::has_app_sources(engine.plan()) as u32,
        match ibc {
            None => 0,
            Some(bytes) => 1 + (!bytes.is_empty()) as u32,
        },
    ]
}
pub(crate) fn owner(s: &Snapshot, r: u64, id: u32, g: u32, submit: bool) -> ([u32; 16], [u64; 9]) {
    use exact_scene::{flag, ChromeItem, Effect, TabBarItem};
    let mut rows = [0; 16];
    rows[0] = s.header.revision as u32;
    rows[1] = (s.header.revision >> 32) as u32;
    if let Some(item) = s.item(id) {
        rows[5] = 1;
        rows[8] = id;
        rows[9] = item.node.generation;
        rows[10] = item.node.flags;
    }
    let pointer = s.row::<Effect>(id).map_or(1, |(e, _)| e.interactive as u64);
    let chrome = s.row::<TabBarItem>(id).is_some() || s.row::<ChromeItem>(id).is_some();
    let allowed = chrome && s.accepts_target(&Target::new(r, id, g));
    (
        rows,
        [
            r,
            id as u64,
            g as u64,
            pointer,
            s.inert(id) as u64,
            chrome as u64,
            allowed as u64,
            submit as u64,
            flag::FIELDSUBMIT as u64,
        ],
    )
}
pub(crate) fn dark(s: &Session, dark: bool) -> [u64; 5] {
    #[cfg(test)]
    let seed = s.seed_ignore_dark;
    #[cfg(not(test))]
    let seed = false;
    [
        s.dark as u64,
        s.pending_theme_refresh as u64,
        (!s.roots.is_empty()) as u64,
        seed as u64,
        dark as u64,
    ]
}
pub(crate) fn open(view: SafeAreaInsets, kept: Option<&[u8]>) -> [u64; 5] {
    [
        cfg!(exact_native) as u64,
        (view != SafeAreaInsets::default()) as u64,
        kept.is_some() as u64,
        kept.map_or(0, |x| x.len() as u64),
        0,
    ]
}
pub(crate) fn settings(plan: &exact_plan::Plan) -> [u64; 5] {
    [
        cfg!(feature = "back-to-first-tab") as u64,
        exact_core_plan::back_guards_required(plan) as u64,
        cfg!(exact_native) as u64,
        cfg!(exact_native_views) as u64,
        0,
    ]
}
pub(crate) fn dialogs(s: &Session) -> [u64; 5] {
    [
        s.dialogs.open.len() as u64,
        s.dialogs.has_pending_open() as u64,
        s.engine.has_pending_dialog_show() as u64,
        0,
        0,
    ]
}
pub(crate) fn fence(s: &Session, want: Option<u64>) -> [u64; 5] {
    let live = s.engine().back_top_visit();
    [
        s.no_open_dialogs() as u64,
        want.is_some() as u64,
        live.is_some() as u64,
        live.unwrap_or_default(),
        want.unwrap_or_default(),
    ]
}

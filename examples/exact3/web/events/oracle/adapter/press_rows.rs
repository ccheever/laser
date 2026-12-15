extern crate event_bindings as k;
use crate::plan::Plan;
use std::collections::BTreeMap;
pub(super) struct PressRows {
    pub(super) manifest: String,
    pub(super) sources: BTreeMap<String, usize>,
    pub(super) aliases: bool,
    pub(super) single: bool,
}
pub(super) fn press_rows(
    p: &Plan,
    templates: &BTreeMap<String, String>,
    redirects: bool,
) -> PressRows {
    let mut data = String::new();
    let mut rows = Vec::new();
    let mut names = Vec::new();
    for route in p.routes.iter() {
        let name = p.str(route.name);
        names.push(name);
        rows.extend([route.notfound as u32, data.len() as u32]);
        data.push_str(p.str(route.pattern));
        rows.extend([data.len() as u32, data.len() as u32]);
        data.push_str(templates.get(name).map_or("", String::as_str));
        rows.push(data.len().try_into().unwrap());
    }
    let n = names.len();
    let mut index = vec![0; n + 2];
    let manifest = k::text(|dst| {
        k::web_events_press_rows(data.as_bytes(), &rows, redirects as u32, &mut index, dst)
    });
    let sources = names
        .into_iter()
        .zip(&index)
        .filter(|(_, i)| **i != u32::MAX)
        .map(|(name, i)| (name.to_owned(), *i as usize))
        .collect();
    PressRows {
        manifest,
        sources,
        aliases: index[n] != 0,
        single: index[n + 1] != 0,
    }
}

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
    let mut routes = Vec::new();
    let mut names = Vec::new();
    let offset = |s: &String| u32::try_from(s.len()).unwrap();
    for route in p.routes.iter() {
        let name = p.str(route.name);
        names.push(name);
        routes.extend([route.notfound as u32, offset(&data)]);
        data.push_str(name);
        routes.push(offset(&data));
        data.push_str(p.str(route.pattern));
        routes.push(offset(&data));
    }
    let mut table = Vec::new();
    for (name, path) in templates {
        table.push(offset(&data));
        data.push_str(name);
        table.push(offset(&data));
        data.push_str(path);
        table.push(offset(&data));
    }
    let n = names.len();
    let mut scratch = vec![0; 5 * n];
    let mut index = vec![0; n + 2];
    let manifest = k::bytes(|dst| {
        k::web_events_press_map(
            data.as_bytes(),
            &routes,
            &table,
            redirects as u32,
            &mut scratch,
            &mut index,
            dst,
        )
    });
    let manifest = String::from_utf8(manifest.expect("no entry found for key")).unwrap();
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

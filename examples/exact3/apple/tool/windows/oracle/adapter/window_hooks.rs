use super::{windows_columns as col, windows_views as views, SwiftHooks};
use crate::windows_abi::{self as k, append, bytes, paths, words};
use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "window_hooks_tests.rs"]
mod tests;

pub const SCROLL_EDGE_HOOKS: &str = include_str!(concat!(env!("WINDOWS_WORK"), "/edge.swift"));

pub(super) fn route_split_specs(plan: &exact_plan::Plan) -> Vec<(u32, u32, u32, u32)> {
    let rows = col::split_rows(plan);
    words(|dst| {
        let n = k::at_route_split_specs(&rows, dst)?;
        if n != -i64::MAX {
            return Ok(n);
        }
        // The typed column has four words per row. Only MAX + 1 can
        // signal invalid here. Let this crate's actual overflow setting
        // raise the original panic before allocation, or request wrapping.
        let wrap = std::hint::black_box(u32::MAX) + 1 == 0;
        k::at_windows_split_mode(&rows, !wrap, dst)
    })
        .chunks_exact(4)
        .map(|r| (r[0], r[1], r[2], r[3]))
        .collect()
}

pub(super) fn route_detent_specs(plan: &exact_plan::Plan) -> Vec<(u32, Vec<String>)> {
    let (ends, text) = col::raw(plan);
    let rows = words(|dst| k::at_route_detent_specs(&ends, &text, dst));
    let mut result = Vec::new();
    let mut rest = rows.as_slice();
    while let [route, count, tail @ ..] = rest {
        let (ranges, next) = tail.split_at(*count as usize * 2);
        let values = ranges
            .chunks_exact(2)
            .map(|s| {
                let start = s[0] as usize;
                String::from_utf8(text[start..start + s[1] as usize].to_vec()).unwrap()
            })
            .collect();
        result.push((*route, values));
        rest = next;
    }
    result
}

pub(crate) fn attach_navigation_hosts(
    navigation: bool,
    route_split: bool,
    development: bool,
    root: &Path,
    sources: &mut Vec<PathBuf>,
) {
    paths(
        root,
        sources,
        &bytes(|dst| k::at_attach_navigation_hosts(navigation, route_split, development, dst)),
    );
}

pub(crate) fn attach_development_sources(
    resident: bool,
    navigation_acceptance: bool,
    development: bool,
    notes_checks: bool,
    app: &str,
    root: &Path,
    sources: &mut Vec<PathBuf>,
) {
    paths(
        root,
        sources,
        &bytes(|dst| {
            k::at_attach_development_sources(
                resident,
                navigation_acceptance,
                development,
                notes_checks,
                app.as_bytes(),
                dst,
            )
        }),
    );
}

pub(super) fn emit_session_hooks(
    out: &mut String,
    window_host: bool,
    in_app_abi: bool,
    in_app_styled: bool,
    resident: bool,
    route_split: bool,
    route_splits: &[(u32, u32, u32, u32)],
    route_detents: &[(u32, Vec<String>)],
) {
    let splits: Vec<_> = route_splits
        .iter()
        .flat_map(|&(a, b, c, d)| [a, b, c, d])
        .collect();
    let (rows, text) = col::words(route_detents);
    append(out, |dst| {
        k::at_emit_session_hooks(
            window_host,
            in_app_abi,
            in_app_styled,
            resident,
            route_split,
            &splits,
            &rows,
            &text,
            dst,
        )
    });
}

pub(super) fn emit_app_hooks(out: &mut String, delivery: bool, carrier: bool) {
    append(out, |dst| k::at_emit_app_hooks(delivery, carrier, dst));
}

// OWNER_LAYOUT

pub(crate) fn owner_policy(plan: &exact_plan::Plan) -> OwnerPolicy {
    let v = views::project(plan);
    let sites = views::sites(plan);
    let codes = col::codes(plan);
    let mut scratch = vec![0; sites.len()];
    let mut d = [0; 14];
    loop {
        let status = k::at_owner_policy(
            plan.router.is_some(),
            !plan.route_inspectors.is_empty(),
            &sites,
            &v.nodes,
            &v.bindings,
            &v.events,
            &v.derives,
            &codes,
            &plan.code,
            &v.spans,
            &v.text,
            &mut scratch,
            &mut d,
        )
        .unwrap();
        if status == -15 {
            let size = (2 * scratch.len()).min(u32::MAX as usize);
            assert!(size > scratch.len());
            scratch.resize(size, 0);
            continue;
        }
        assert_eq!(status, 14);
        break;
    }
    OwnerPolicy {
        enabled: d[0] != 0,
        keep_height: d[1] != 0,
        owner_keyboard: d[2] != 0,
        regions: d[3] != 0,
        inspector: d[4] != 0,
        search_detail: d[5] != 0,
        inset_padding: d[6] != 0,
        dynamic_inset_padding: d[7] != 0,
        scroll_credit: d[8] != 0,
        reorder_credit: d[9] != 0,
        element_scroll: d[10] != 0,
        scroll_indicators: d[11] != 0,
        scroll_completion: d[12] != 0,
        routed: d[13] != 0,
    }
}

pub(super) fn emit_owner_hooks(out: &mut String, hooks: &SwiftHooks) {
    let (rows, text) = col::words(&hooks.route_detents);
    append(out, |dst| {
        k::at_emit_owner_hooks(
            &col::hooks(hooks),
            &col::owner(hooks.owner),
            hooks.appearance,
            &rows,
            &text,
            dst,
        )
    });
}

impl SwiftHooks {
    pub(crate) fn select_chrome_badges(&mut self, chrome: bool, sources: &mut Vec<PathBuf>) {
        let data = bytes(|dst| k::at_select_chrome_badges(chrome, self.appearance, dst));
        self.chrome_badges = !data.is_empty();
        paths(&crate::root(), sources, &data);
    }
    pub(super) fn emit_scroll_base(&self, out: &mut String, scroll: &str) {
        append(out, |dst| {
            k::at_emit_scroll_base(self.appearance, self.pinned_headers, scroll.as_bytes(), dst)
        });
    }
    pub(super) fn emit_viewport_hooks(&self, out: &mut String) {
        append(out, |dst| {
            k::at_emit_viewport_hooks(
                self.fold_env,
                self.field,
                self.native_views,
                self.keyboard_geometry,
                dst,
            )
        });
    }
}

pub(crate) fn attach_effect_hosts(
    plan: &exact_plan::Plan,
    canvas: bool,
    resident: bool,
    dynamic_core: bool,
    uses_transform: bool,
    sources: &mut Vec<PathBuf>,
) -> (bool, bool, bool) {
    let candidates: Vec<_> = plan
        .nodes
        .iter()
        .enumerate()
        .map(|(i, _)| {
            exact_core_plan::selectable_text::<{ u32::MAX }>(plan, exact_plan::NodesId(i as u32))
                as u8
        })
        .collect();
    let data = bytes(|dst| {
        k::at_attach_effect_hosts(
            canvas,
            resident,
            dynamic_core,
            uses_transform,
            exact_core_plan::uses_text_selection(plan),
            &candidates,
            exact_core_plan::uses_selection_group(plan),
            exact_core_link::plan_uses_gradient(plan),
            exact_core_link::plan_uses_box_shadow(plan),
            exact_core_link::plan_uses_scroll_edge(plan),
            dst,
        )
    });
    paths(&crate::root(), sources, &data[1..]);
    (data[0] & 1 != 0, data[0] & 2 != 0, data[0] & 4 != 0)
}

pub(crate) fn select_menus(
    out: &mut String,
    sources: &mut Vec<PathBuf>,
    chrome: bool,
    menus: bool,
    contexts: bool,
    images: bool,
) {
    paths(
        &crate::root(),
        sources,
        &bytes(|dst| k::at_select_menus(chrome, menus, contexts, images, true, dst)),
    );
    append(out, |dst| {
        k::at_select_menus(chrome, menus, contexts, images, false, dst)
    });
}

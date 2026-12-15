"""Supply the typed plan loans in the disposable product constructor."""


from pathlib import Path


def install(text, replace, splice):
    text = replace(text, 'use viewport::{after, layout_refusal, release_room, sample};',
                   'use viewport::{after, layout_refusal, release_room};')
    text = replace(text, 'use exact_core_plan::{tabs, TABS};', 'use exact_core_plan::TABS;')
    text = replace(text, 'TABS, tabs(&plan)', 'TABS, ce_plan_tabs(&plan)')
    text = replace(text, 'const QUEUE_BOUND: usize = 16;', '''const QUEUE_BOUND: usize = 16;

fn ce_plan_tabs(plan: &exact_plan::Plan) -> u32 {
    let mut image = vec![0u32; 26];
    image.extend(plan.routes.iter().map(|r| r.tab as u32));
    ce_bindings::ce_plan_tabs(&mut image).unwrap()
}''')
    text = splice(text, '        let links = Links {\n            // Explicit product metrics',
                  '        let sample = sample(host.viewport)',
                  Path('oracle/adapter/selection.rs').read_text())
    text += '\n' + Path('oracle/adapter/detail.rs').read_text()
    text += '\n' + Path('oracle/adapter/usage.rs').read_text()
    text = splice(text, '        let sample = sample(host.viewport)', '        Self::build_shell(', '''
        let v = host.viewport;
        let mut row = [0; 3];
        match ce_bindings::ce_product(v.width.to_bits(), v.height.to_bits(), v.font.to_bits(), &mut row).unwrap() {
            0 => (),
            tag @ (1 | 2) => return Err(ce_engine_detail(tag, "")),
            _ => unreachable!(),
        }
        let sample = (Constraints::new(row[0] as _, row[1] as _),
                      BodyFont::from_points(f32::from_bits(row[2])).unwrap());
''')
    text = replace(text, '(DATA && used.contains_key("resource.exactViewport"))',
                   '''(ce_bindings::ce_product_loans(DATA, EDITS, ROUTES, cfg!(exact_native),
                    false, false, ce_usage(DATA, None, used), false).unwrap() & 4 != 0)''')
    text = replace(text, 'if links.routes.is_some() && plan.router.is_some() {', '''let loans = ce_bindings::ce_product_loans(DATA, EDITS, ROUTES, cfg!(exact_native),
            links.routes.is_some(), plan.router.is_some(), false, false).unwrap();
        if loans & 1 != 0 {''')
    text = replace(text, 'exact_core_route::canonical_url(plan, None)', 'ce_route::canonical_url(plan, None)')
    text = replace(text, 'let scene = match EDITS || ROUTES {', 'let scene = match loans & 2 != 0 {')
    text = splice(text, '        let choices = SELECT & links.property_mask;', '        let sites = publication::Sites::new(', '''
        let mut tabs = None;
        loop {
            match ce_bindings::ce_product_tabs(ROUTES, SELECT, links.property_mask,
                exact_core_plan::TABS, tabs.is_some(), tabs.unwrap_or(0)).unwrap() {
                0 => break,
                1 => tabs = Some(ce_plan_tabs(plan)),
                2 => return Err(ce_engine_detail(3, "")),
                _ => unreachable!(),
            }
        }
        let window = make_window(used);
        let retain = ce_bindings::ce_product_loans(DATA, EDITS, ROUTES, cfg!(exact_native),
            false, false, false, ce_usage(DATA, Some(plan), used)).unwrap();
        let reply_epoch = (retain & 8 != 0).then_some(epoch.clone());
''')
    return text

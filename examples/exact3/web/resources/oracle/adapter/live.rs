fn independent_turns(plan: &Plan) -> bool {
    let mut known = 0u32;
    let mut answers = 0u32;
    loop {
        let next = web_resource_turn_query(known, answers).unwrap();
        let yes = match next {
            0 => return false,
            1 => return true,
            2 => !plan.component_defs.is_empty(),
            3 => !plan.mutations.is_empty(),
            4 => plan.facts.replies.enabled(),
            5 => !plan.resource_pages.is_empty(),
            6 => crate::list_window::enabled(plan),
            7 => crate::web_persist::has_persisted_slots(plan),
            8 => crate::app_data::esm::enabled(plan),
            9 => crate::derive::needs_transaction(plan),
            10 => crate::mode::changing(plan),
            11 => props::live(plan),
            12 => crate::projection::nodes::discrete_control(plan),
            13 => crate::projection::nodes::controlled(plan),
            14 => !plan.resources.is_empty(),
            15 => !plan.handlers.is_empty(),
            16 => !plan.timers.is_empty(),
            17 => crate::active::admits_text_plan(plan),
            18 => crate::commands::enabled(plan),
            19 => plan
                .view_handlers()
                .any(|h| crate::events::key_record(plan, &h)),
            20 => crate::drawing::Drawings::any_surface(plan),
            21 => crate::active::events::hover(plan),
            22 => crate::admission::clock::enabled(plan),
            23 => crate::admission::clock::action_clock(plan),
            24 => !plan.list_maxima.is_empty(),
            25 => crate::active::writable(plan)
                .iter()
                .any(|&id| crate::list_maximum::contains(plan, plan.slots[id as usize].ty)),
            26 => active::changing_regions(plan),
            _ => unreachable!(),
        };
        let mask = 1u32 << (next - 2);
        known |= mask;
        answers |= mask * u32::from(yes);
    }
}

fn probe(which: u32, fact: impl Fn(u32) -> bool) -> bool {
    let mut known = 0u32;
    let mut answers = 0u32;
    loop {
        match web_resource_probe(which, known, answers).unwrap() {
            0 => return false,
            1 => return true,
            next => {
                let mask = 1u32 << (next - 2);
                assert_eq!(known & mask, 0);
                answers |= mask * u32::from(fact(next - 2));
                known |= mask;
            }
        }
    }
}

fn live_fact(plan: &Plan, id: u32) -> bool {
    match id {
        0 => independent_turns(plan),
        1 => !plan.resources.is_empty(),
        2 => crate::routes::enabled(plan),
        3 => crate::active::events::reach::enabled(plan),
        4 => crate::window_mode::enabled(plan),
        5 => extended_events(plan),
        6 => active::form(plan),
        _ => unreachable!(),
    }
}

pub(crate) fn ordinary_live(plan: &Plan) -> bool {
    probe(1, |i| live_fact(plan, i))
}

pub(crate) fn live(plan: &Plan, snapshot: bool) -> bool {
    if snapshot {
        return web_resource_live(1, 0, 0, 0, 0, 0, 0, 0).unwrap();
    }
    probe(2, |i| live_fact(plan, i))
}

fn transactional_fact(plan: &Plan) -> bool {
    probe(0, |n| match n {
        0 => independent_turns(plan),
        1 => crate::height_drag::releases(plan),
        2 => plan.facts.local_style_turn(),
        3 => crate::window_mode::enabled(plan),
        4 => extended_events(plan),
        5 => crate::projection::nodes::controlled(plan),
        6 => crate::control::admission::outside(plan),
        7 => sources::platforms(plan),
        8 => crate::admission::auth::declared(plan),
        9 => sources::keyed(plan),
        10 => plan
            .resources
            .iter()
            .any(|r| sources::graphql(plan).any(|name| name == plan.str(r.source))),
        11 => plan
            .slots
            .iter()
            .any(|s| s.owner.is_some() && sources::delayed(plan, s)),
        12 => plan
            .view_handlers()
            .any(|h| h.event == exact_plan::EventKind::Reachend),
        13 => plan
            .view_handlers()
            .any(|h| h.event == exact_plan::EventKind::Navigate),
        _ => unreachable!(),
    })
}

pub(crate) fn has_live_style(plan: &Plan) -> bool {
    let (choices, lengths): (Vec<_>, Vec<_>) = plan
        .view_bindings()
        .map(|b| {
            (
                crate::bindings::styles::live_choice(plan, &b) as u8,
                crate::bindings::live_length(plan, &b) as u8,
            )
        })
        .unzip();
    web_resource_has_live_style(&choices, &lengths).unwrap() == 1
}

pub(crate) fn link_color(plan: &Plan, b: &exact_plan::BindingsRow, tag: &str) -> bool {
    let candidate = web_resource_link_color(b.id.into(), tag.as_bytes(), 0).unwrap();
    let text = candidate
        && matches!(
            crate::lowering::lower(plan, b.expr).map(|v| v.value),
            Ok(crate::lowering::Expr::Text(_))
        );
    web_resource_link_color(b.id.into(), tag.as_bytes(), text as u8).unwrap()
}

pub(crate) fn slots<'a>(plan: &'a Plan) -> &'a [u32] {
    match web_resource_slot_source(plan.facts.cold_region.is_some() as u8).unwrap() {
        1 => &plan.facts.cold_region.as_ref().unwrap().slots,
        0 => plan.facts.slots.get_or_init(|| active::reached(plan)),
        _ => unreachable!(),
    }
}

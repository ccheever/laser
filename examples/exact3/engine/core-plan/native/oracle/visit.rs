// Build this driver twice against the same crate modules. One run per
// bypass replaces just that entry at its call boundary.
fn main() {
    use crate::{native_tables as t, presentation as p};
    use exact_plan::{
        asm::{Arg, Asm},
        builder::PlanBuilder,
        ActionsId, BindingKind as Kind, BindingsId, BindingsRow, EventKind, Opcode,
    };
    let mute = std::env::args().nth(1).unwrap_or_default();
    macro_rules! visit {
        ($key:ident,$call:expr,$fallback:expr) => {{
            let name = stringify!($key);
            #[cfg(probe_adapter)]
            let before = HITS.load(std::sync::atomic::Ordering::Relaxed);
            let entry = || {
                if mute == name {
                    return $fallback;
                }
                $call
            };
            let answer = entry();
            if mute != name {
                #[cfg(probe_adapter)]
                assert!(
                    HITS.load(std::sync::atomic::Ordering::Relaxed) > before,
                    "{name} bypassed K"
                );
            }
            println!("{name} {answer:?}");
        }};
    }
    let mut b = PlanBuilder::new(0, 0);
    let mut bindings = Vec::new();
    for (kind, id, s) in [
        (Kind::Prop, 40, "cover"),
        (Kind::Prop, 121, "yes"),
        (Kind::Prop, 72, "medium"),
        (Kind::Style, 62, "90deg"),
        (Kind::Style, 143, "all 1s linear"),
        (Kind::Prop, 75, "missing"),
        (Kind::Style, 117, "center"),
    ] {
        let mut a = Asm::new();
        a.str(b.str(s));
        bindings.push(BindingsRow {
            kind,
            id,
            expr: b.code(a),
            written: true,
        });
    }
    let mut a = Asm::new();
    a.str(b.str("exact-gesture"));
    a.str(b.str("enabled"));
    a.op(Opcode::NativeProps, &[Arg::U32(1)]);
    bindings.push(BindingsRow {
        kind: Kind::Prop,
        id: 219,
        expr: b.code(a),
        written: true,
    });
    let id = b.node(
        0,
        None,
        None,
        0,
        &bindings,
        &[(EventKind::Pan, ActionsId(0), &[][..])],
        None,
    );
    let plan = b.plan();
    let node = plan.node(id);
    visit!(shortcut, t::appkit_settings_shortcut("meta+Comma"), false);
    visit!(window, t::appkit_window_name("console"), false);
    visit!(role, t::is_alertdialog_role("alertdialog"), false);
    visit!(popover, t::is_popover_command("hide-popover"), false);
    visit!(hide, t::is_popover_hide_action("HIDE"), false);
    visit!(root, t::uikit_refuses_popover_root(true, false), false);
    visit!(
        close,
        t::uikit_admits_popover_close(false, true, true),
        false
    );
    visit!(
        viewport,
        t::literal_viewport_cover(plan, &bindings[0]),
        false
    );
    visit!(
        scene,
        t::uikit_scene(crate::AdmissionHost::UIKit, None),
        false
    );
    visit!(handlers, t::handlers(plan), 0);
    visit!(host, t::selection(plan), 1);
    visit!(native, t::selection_for_native(plan, true), 0);
    // Const-generic dispatch is evaluated by K during table generation.
    // Compare every public slot to the original const constructor.
    const TABLES: [t::NativeTables; 256] = [/* TABLES */];
    const LAST: u8 = TABLES[255].mask();
    assert_eq!(LAST, 255);
    let mut slots = Vec::new();
    if mute != "descriptors" {
        for t in TABLES {
            slots.push(t.mask());
            #[cfg(exact_native)]
            slots.extend(
                [
                    t.field.is_some(),
                    t.viewport.is_some(),
                    t.title.is_some(),
                    t.effect.is_some(),
                    t.dialog.is_some(),
                    t.dialog_part.is_some(),
                    t.snap.is_some(),
                    t.presentation.is_some(),
                ]
                .map(u8::from),
            );
        }
    }
    println!("descriptors {slots:?}");
    visit!(
        sheet,
        {
            let mut a = crate::Admission::default();
            t::check_sheet(plan, &node, &bindings[2], false, &mut a);
            a.missing
        },
        Default::default()
    );
    let core = exact_core::CoreSession::new(1);
    visit!(
        scroll,
        t::scroll_edges(&core, exact_core::SlotId::initial(0), true),
        [1; 4]
    );
    visit!(owner, t::is_refresh_owner(3), false);
    visit!(refreshing, t::node_binds_refreshing(plan, &node), false);
    visit!(
        binding,
        t::binding_is_refreshing(plan, BindingsId(1)),
        false
    );
    let policy = p::Presentation {
        rotation: Some(([0., 0., -1.], 45.)),
        ..Default::default()
    };
    visit!(angle, policy.planar_rotation(), None);
    visit!(styled, policy.styled(), false);
    visit!(pan, p::hears_pan(plan), false);
    visit!(selects, p::selects(&bindings[3]), false);
    visit!(carries, p::carries(plan, &bindings[3]), false);
    visit!(layout, p::uses_layout_motion(plan), false);
    visit!(
        android,
        p::android_motion_refusal(plan, &bindings[3], false),
        None
    );
    visit!(appkit, p::appkit_transition(plan, &bindings[4]), false);
    visit!(planar, p::planar_rotation(plan, &bindings[3]), None);
    visit!(
        handles,
        p::invalid_handles(plan).collect::<Vec<_>>(),
        Vec::new()
    );
    visit!(resolve, p::resolve(plan), Default::default());
    visit!(origin, p::scale_origin(plan, &node, &bindings[6]), true);
    visit!(gesture, p::has_gesture(plan, &node), false);

    #[cfg(exact_native)]
    {
        let table = t::NativeTables::select::<255>();
        let props = exact_core::scene_delta::Properties::default();
        visit!(native_binding, t::binding(&bindings[0]), 0);
        visit!(
            admission,
            {
                let mut a = crate::Admission::default();
                table.admit(plan, false, &mut a);
                a.missing
            },
            Default::default()
        );
        visit!(empty, t::CommandTargets::default().is_empty(), false);
        visit!(
            record,
            {
                let mut map = t::CommandTargets::default();
                map.record("a".to_string(), 8);
                map.record("a".to_string(), 5);
                map.resolve("a")
            },
            None
        );
        let mut map = t::CommandTargets::default();
        map.record("x".into(), 17);
        visit!(lookup, map.resolve("x"), None);
        visit!(
            field,
            {
                let mut hint = exact_scene::FieldHints::default();
                hint.substitutions_off = 7;
                table.field.unwrap()(&props, "email", &mut hint).unwrap();
                hint.substitutions_off
            },
            7
        );
        visit!(
            dialog,
            table.dialog.unwrap()(&props).unwrap(),
            (0, String::new(), 0)
        );
        visit!(
            part,
            table.dialog_part.unwrap()(&props).unwrap(),
            (Some(0), true)
        );
        visit!(
            viewport_reader,
            {
                let mut side = exact_scene::Sides::default();
                table.viewport.unwrap()(&props, 5, &mut side).is_ok()
            },
            false
        );
        visit!(
            title_reader,
            {
                let mut side = exact_scene::Sides::default();
                table.title.unwrap()(&props, 5, &mut side).is_ok()
            },
            false
        );
        visit!(
            effect,
            {
                let mut side = exact_scene::Sides::default();
                table.effect.unwrap()(5, Some(0.125), Some(false), true, &mut side);
                format!("{side:?}")
            },
            String::new()
        );
        visit!(
            snap,
            {
                let mut side = exact_scene::Sides::default();
                table.snap.unwrap()(
                    &core,
                    exact_core::SlotId::initial(0),
                    5,
                    51,
                    [0., 0., 3., 5.],
                    Some((1, 3, [4., 5.])),
                    &mut side,
                );
                format!("{side:?}")
            },
            String::new()
        );
        visit!(
            table_presentation,
            table.presentation.unwrap()(plan),
            Default::default()
        );
    }
}

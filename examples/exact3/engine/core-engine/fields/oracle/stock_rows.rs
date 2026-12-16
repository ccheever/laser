// Inserted as one extra test inside the stock material_tests module.
// It runs before the adapter is installed. No K answer enters this file.
#[test]
fn fields_stock_rows() {
    use exact_core::scene_delta::StringProperty::{Id, Label, TestId};
    use exact_core_plan::paint::*;
    use exact_scene::{Side, Sides};
    macro_rules! emit {
        ($tag:literal $(, $arg:expr)*) => {
            println!("FIELDS\t{}{}", $tag, [$(format!("\t{}", $arg)),*].concat())
        }
    }
    for word in [
        "style.cursor",
        "handlers.event.pointerdown",
        "handlers.event.pointermove",
        "handlers.event.pointerup",
        "handlers.event.reorderdrop",
        "prop.reorderFor",
        "prop.reorderGroup",
        "prop.reordergroup",
    ] {
        let counts = [(word.to_owned(), 1)].into_iter().collect();
        emit!("uses", word, uses_pointer(&counts), uses_reorder(&counts));
    }
    for n in [0, 1, 7, 8, 9] {
        let layers = vec![
            ShadowLayer {
                geometry: [0; 4],
                colour: ShadowColour::Fixed(255),
                inset: false
            };
            n
        ];
        let paint = PaintInputs {
            shadows: &layers,
            ..Default::default()
        };
        let wire = box_shadow_row(1, Some(&paint)).map_or_else(|| "-".to_owned(), |v| v.1);
        emit!("shadow", n, wire);
    }
    for bits in [
        0x3f800000, 0x3f7ffff0, 0x3f7fffef, 0x3f800008, 0x3f800009, 0x3f800020,
    ] {
        let value = f32::from_bits(bits);
        let paint = PaintInputs {
            press_opacity: Some(value),
            press_scale: Some(value),
            ..Default::default()
        };
        let answer = press_feedback_row(1, Some(&paint))
            .map(|r| (r.flags, r.opacity.to_bits(), r.scale.to_bits()))
            .unwrap_or_default();
        emit!("press", bits, answer.0, answer.1, answer.2);
    }
    for code in [0, 1, 265, u16::MAX] {
        let paint = PaintInputs {
            scroll_edge_effect: code,
            ..Default::default()
        };
        let result = scroll_edge_row(1, Some(&paint))
            .map(|r| (r.effect, r.soft, r.hard))
            .unwrap_or_default();
        emit!("edge", code, result.0, result.1, result.2);
    }
    for tx in [0.0, 2.5, -4.5] {
        let paint = PaintInputs {
            translate: Some([tx, 0.0]),
            ..Default::default()
        };
        let result = transform_row(1, Some(&paint), Default::default());
        emit!(
            "transform",
            tx.to_bits(),
            result.is_some(),
            result.map_or(0, |r| r.tx.to_bits())
        );
    }
    let entry = AnimEntry {
        name: "go".into(),
        duration_ms: 100f32.to_bits(),
        delay_ms: 0,
        iterations: 1f32.to_bits(),
        infinite: false,
        paused: true,
        direction: 2,
        fill_mode: 3,
        easing: AnimEasing::Linear,
        stops: vec![AnimStop {
            offset: 0.5f32.to_bits(),
            easing: None,
            opacity: None,
            translate: None,
            scale: None,
            rotate: None,
            background: None,
        }]
        .into(),
    };
    let paint = PaintInputs {
        enter_anims: &[entry],
        ..Default::default()
    };
    let (row, wire) = keyframe_anim_row(1, Some(&paint)).unwrap().unwrap();
    emit!("motion", row.flags, wire);
    // Verify both validation levels and the first error when two are invalid.
    for (off,x1,x2,level) in [
        (2.0f32,2.0f32,1.0f32,1), (f32::NAN,f32::NAN,1.,1),
        (-0.5,0.,-1.,1), (0.5,0.,1.,0), (0.5,0.,1.,1),
        (2.,0.,1.,0), (0.5,2.,1.,1), (0.5,2.,1.,2),
        (0.,0.,1.,1), (1.,0.,1.,1), (0.5,f32::NAN,1.,1),
    ] {
        let bezier = AnimEasing::CubicBezier([x1.to_bits(),0,x2.to_bits(),0]);
        let mut anim = paint.enter_anims[0].clone();
        anim.name = "n".into();
        anim.stops[0].offset = off.to_bits();
        if level == 1 { anim.stops[0].easing = Some(bezier); }
        if level == 2 { anim.easing = bezier; }
        let input = PaintInputs { enter_anims: &[anim], ..Default::default() };
        let (success, answer) = match keyframe_anim_row(7, Some(&input)) {
            Ok(Some((row,wire))) => (row.flags,wire),
            Err(message) => (0,message),
            Ok(None) => panic!("animation unexpectedly absent"),
        };
        emit!("keyframe",off.to_bits(),x1.to_bits(),x2.to_bits(),level,success,answer);
    }
    let (mut engine,_) = boot_engine("component App\n  view\n    column\n      box testId=\"fields\" id=\"sheet\" cursor=\"pointer\"\n");
    let Answered::Node(Some(node)) = engine
        .sync(Question::Find {
            test_id: "fields".into(),
        })
        .unwrap()
    else {
        panic!("missing fields")
    };
    let session = engine.session.as_ref().unwrap();
    let slot = engine.view.numbers.id(node).unwrap();
    let props = engine.properties(node).unwrap();
    let (decl, key) = engine.place(node).unwrap();
    let site =
        exact_core_plan::Site::with_styles(&engine.plan, exact_plan::NodesId(decl), None, None);
    let packed = u64::from(slot.slot) | (u64::from(slot.generation) << 32);
    emit!(
        "slot",
        node,
        packed,
        decl,
        key.is_some(),
        engine.properties(node).is_some()
    );
    let lines = engine.journal_lines();
    assert_eq!(lines, session.journal());
    emit!("journal", lines.len());
    let order = [Id, Label, TestId, Id];
    let strings = engine.retained_strings(node, &order).unwrap();
    let token = |value: Option<&str>| match value {
        None => 0,
        Some("fields") => 1,
        Some("sheet") => 2,
        _ => panic!("unexpected text"),
    };
    let handles: Vec<_> = strings
        .iter()
        .map(|v| token(v.as_deref()).to_string())
        .collect();
    emit!("retained", handles.join(","));
    let control = control_type_of(&engine.plan, &engine.view.sites, session, slot);
    emit!("control", control.is_some());
    emit!("dialog", dialog_command_of(session, slot).is_some());
    emit!(
        "separator",
        separator_role(exact_scene::Kind::Box, &props).is_some()
    );
    let mut sides = Sides::default();
    pointer_target(&engine.plan, site, node, &mut sides);
    let pointer = exact_scene::PointerTarget::of(&sides).get(&u64::from(node));
    emit!(
        "pointer",
        decl,
        pointer.is_some(),
        pointer.map_or(false, |r| !r.1.is_empty())
    );
    let n = engine.plan.node(exact_plan::NodesId(decl));
    assert!(n.parent.is_some() && n.handlers.iter().next().is_none());
    emit!(
        "sitefacts",
        site.root,
        site.press,
        site.clips,
        site.content_sizing,
        exact_core_plan::Site::section_header(&engine.plan, exact_plan::NodesId(decl))
    );
    {
        use exact_core::scene_delta::columns::{link, Value};
        let mut held = None;
        let write = link(|_, _| unreachable!()).write;
        write(
            &mut held,
            exact_schema::PropId::TabIndex as u16,
            Some(&Value::Int(7)),
        )
        .unwrap();
        write(
            &mut held,
            exact_schema::PropId::RetainFocus as u16,
            Some(&Value::Bool(true)),
        )
        .unwrap();
        keyboard_hints(held.unwrap().as_ref(), node, &mut sides);
        emit!(
            "hints",
            exact_scene::KeyboardHints::of(&sides)
                .get(&u64::from(node))
                .unwrap()
                .0
                .flags
        );
    }
    engine
        .view
        .sites
        .publish_refresh(&mut sides, node, exact_scene::Kind::Box, decl, &props);
    emit!(
        "refresh",
        exact_scene::Refresh::of(&sides).contains_key(&u64::from(node))
    );
    for (command, target) in [
        ("show-modal", "sheet"),
        ("request-close", "sheet"),
        ("close", "sheet"),
        ("other", "sheet"),
        ("close", "other"),
    ] {
        let s = engine.session.as_mut().unwrap();
        let verdict = run_dialog_command_button(s, command, target);
        let action = if matches!(verdict, exact_engine_api::Verdict::Accepted) {
            if s.open_modals()
                .is_some_and(|v| v.iter().any(|id| id == target))
            {
                1
            } else {
                2
            }
        } else {
            0
        };
        emit!("action", command, target, action);
    }
}

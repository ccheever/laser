// Appended to separate scratch roots to reach crate-private operations.
// Both executables print the same observations. Neither contains expected answers.
fn main() {
    use gesture::*;
    let p = Property::Opacity;
    for wire in 0..=u8::MAX {
        println!(
            "step {wire} {:?}",
            StepPosition::from_wire(wire).map(|s| s.name())
        );
    }
    for text in [
        "",
        "1ms",
        "-0s",
        "ease",
        "steps(1,end)",
        "a,b(c,d),",
        "a,,b",
        "linear(",
    ] {
        println!(
            "parse {:?} {:?} {:?}",
            parse::time(text),
            parse::easing(text),
            parse::split_top_level(text, ',')
        );
    }
    link_animations();
    println!("css {:?}", animation::easing_css(&Easing::EaseInOut));
    let mut slots = animation::Slots::default();
    for role in [
        animation::Role::Time,
        animation::Role::Time,
        animation::Role::Time,
        animation::Role::Fill,
        animation::Role::Fill,
    ] {
        println!("slot {}", slots.fill(role));
    }
    let frames = Keyframes::parse("0%{opacity:0}100%{opacity:1}").unwrap();
    println!("rule {:?} {:?}", frames.validate(), frames.0[0].axis_tags());
    let animation = Animations::parse("fade 1s linear").unwrap().0.remove(0);
    let play = AnimationPlay {
        animation,
        start: 2.,
        hold: None,
        dark: false,
        pending: Some(2.),
        clock_wait: false,
    };
    for when in [-1., 0., 0.5, 1., 2.] {
        println!(
            "play {:?} {:?}",
            play.animation.sample_time(when),
            play.end_at(when)
        );
    }
    let decl = Transition::new(
        TransitionProperty::All,
        1.,
        TimingFunction::Easing(Easing::Linear),
    );
    let running = transition::Running::start(
        &decl,
        Value::ZERO,
        Value::scalar(1.),
        Value::ZERO,
        0.,
        Value::ZERO,
        1.,
    );
    println!(
        "transition {:?} {:?}",
        running.start_at(0.),
        running.end_time()
    );
    let mut e = Engine::new();
    println!("validate {:?}", engine::probe_engine());
    println!(
        "spring {} {:?}",
        e.has_spring_transition(1, p),
        e.path_ends(1)
    );
    e.set_animation_timeline(2, Some((NamedTimeline::Source(1), [0., 10.])));
    for flag in [true, false] {
        e.set_node_sampled(1, flag);
        e.set_drag_timeline(1, Some(flag));
        println!("sampled {} {}", e.node_sampled(1), e.is_lowered(p));
    }
    e.set_drag_timeline(1, None);
    for v in [0., 1., f64::NAN] {
        println!(
            "settle {:?}",
            e.observe_settled(Change {
                node: 1,
                property: p,
                value: Value::scalar(v),
                velocity: None
            })
        );
    }
    e.trim();
    println!(
        "reclaim {} {:?}",
        e.reclaim_played(1, p),
        e.running_transitions().collect::<Vec<_>>()
    );
    println!(
        "edge {:?} {:?} {:?}",
        EdgeYield::default(),
        PlatformFeel::android(),
        PlatformFeel::web()
    );
    println!(
        "action {} {:?}",
        TouchAction::AUTO.intersect(TouchAction::NONE).bits(),
        GestureError::from(EngineError::NonFinite)
    );
    let mut arena = GestureArena::new();
    println!(
        "arena {} {} {:?}",
        arena.active_contact_count(),
        arena.is_active(GestureId(42)),
        arena.now()
    );
    println!(
        "script {:?}",
        GestureScript::new()
            .down_at_edge(1, &[1], [0., 1.], 0., EdgeDistances::default())
            .run_arena(&mut arena)
    );
    let kind = GestureCommitKind::SwipeRight;
    println!(
        "commit {} {} {}",
        kind.wire_id(),
        kind.is_valid(),
        kind.format_payload()
    );
    let program = GestureProgram::swipe(1, CommitDirection::Positive, 64., 0.2, None);
    println!(
        "check {:?} {:?}",
        GestureSpec::tap().validate(),
        program.validate()
    );
    let map = RangeMap {
        in_min: 0.,
        in_max: 1.,
        out_min: -3.,
        out_max: 2.,
        clamp: true,
    };
    let (mut l, mut h) = (-1., 3.);
    let x = program::eval_scalar_bounds(
        1.,
        1.,
        -0.5,
        TransferBounds::Clamp { min: 0., max: 1. },
        p,
        &mut l,
        &mut h,
    );
    println!(
        "transfer {:?} {x:?} {l:?} {h:?} {:?}",
        map.eval(2.),
        program::domain_floors(p)
    );
    println!(
        "velocity {:?} {:?}",
        program::clamp_velocity(Value::scalar(123456.)),
        program::select_detent(0., 2., 0.5, &[0., 1.])
    );
    let reorder = ReorderSession::new();
    println!(
        "reorder {} {} {}",
        reorder.has_lists(),
        reorder.is_active(),
        reorder.is_row_hidden(1, &e)
    );
    let mut rt = GestureRuntime::new();
    let id = rt.register(program).unwrap();
    println!(
        "runtime {:?} {:?}",
        rt.platform_feel(),
        rt.height_program_nodes()
    );
    println!(
        "cancel {:?} {:?}",
        rt.cancel_node(1, &mut e),
        rt.unregister(id, &mut e)
    );
    println!("detach {:?}", rt.detach_node(1, &mut e));
    for node in 1..MAX_RECOGNIZERS {
        rt.register_dsl(node as u64, "tap").unwrap();
    }
    println!("rollback {:?}", rt.register_dsl(555, "tap;tap"));
    println!("retry {:?}", rt.register_dsl(555, "tap"));
}

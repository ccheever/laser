#[test]
fn cp_clock_stage_vectors() {
    use exact_core::{
        scene_delta::{columns, Operand, StringProperty},
        CoreSession,
    };
    static LINK: columns::Link = columns::link(|_, _| {});
    let mut core = CoreSession::new(1);
    let mut names = exact_core::scene_names::Names::default();
    let id = core.turn(|turn| turn.create_text("")).unwrap();
    names.show(id, false).unwrap();
    let mut live = LiveTimes::default();
    let mut ctx = TimeContext::default();
    for (at, tag, dt, fmt, offset) in [
        (0., "time", Some(0.), "timer", 0.),
        (999., "-", None, "-", 0.),
        (1000., "-", None, "-", 0.),
        (3600000., "-", None, "-", 0.),
        (3600000., "time", Some(0.), "timer", 0.),
        (3600001., "-", Some(3601001.), "countdown", 0.),
        (3601001., "-", None, "-", 0.),
        (3601002., "-", Some(0.), "relative", 0.),
        (3660000., "-", None, "-", 0.),
        (3660001., "-", None, "time-medium", -60.),
        (3660002., "-", None, "-", 60.),
        (3660003., "-", None, "other", 60.),
        (3660004., "-", None, "date-long", 60.),
        (3660005., "div", None, "-", 60.),
        (3660006., "time", Some(-1.), "-", 0.),
    ] {
        ctx.utc_offset = offset;
        let (next, changed) = core
            .turn(|turn| {
                if tag != "-" {
                    turn.set_string_property(id, StringProperty::SemanticTag, tag)?;
                }
                if dt.is_some() {
                    turn.set_column(
                        &LINK,
                        id,
                        PropId::Datetime as u16,
                        columns::Kind::Float,
                        dt.map(Operand::Number),
                    )?;
                }
                if fmt != "-" {
                    turn.set_column(
                        &LINK,
                        id,
                        PropId::TimeFormat as u16,
                        columns::Kind::Str,
                        Some(Operand::Text(fmt)),
                    )?;
                }
                live.stage(turn, &mut names, at, &ctx)
            })
            .unwrap();
        live = next;
        let node = live.nodes.get(&id);
        let hex = |s: Option<&String>| {
            s.map_or("-".to_owned(), |v| {
                v.bytes().map(|b| format!("{b:02x}")).collect::<String>()
            })
        };
        println!(
            "CLOCK stage {} {tag} {} {fmt} {} {} {} {} {} {} {}",
            at.to_bits(),
            dt.map_or("-".into(), |x| x.to_bits().to_string()),
            offset.to_bits(),
            u8::from(changed),
            live.nodes.len(),
            live.due().map_or("-".into(), |x| x.to_bits().to_string()),
            hex(node.and_then(|n| n.text.as_ref())),
            hex(node.and_then(|n| n.reserve.as_ref())),
            u8::from(live.has_text(id))
        );
    }
}

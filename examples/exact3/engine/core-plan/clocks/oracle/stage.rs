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
    let n1 = f64::from_bits(0x7ff8000000000001);
    let n2 = f64::from_bits(0x7ff8000000000002);
    let original = [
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
    ];
    let mut cases: Vec<_> = original
        .into_iter()
        .map(|r| (false, r, 0., "UTC"))
        .collect();
    cases.splice(
        0..0,
        [
            (true, (0., "-", Some(0.), "-", 0.), 0., "UTC"),
            (true, (0., "span", Some(0.), "-", 0.), 0., "UTC"),
        ],
    );
    for (fmt, zone, next_zone, at, next, offset, off2, epoch, epoch2) in [
        ("timer", "UTC", "UTC", 5000., f64::NAN, 0., 0., 0., 0.),
        ("timer", "UTC", "UTC", f64::NAN, 5000., 0., 0., 0., 0.),
        ("timer", "UTC", "UTC", 3600000., 0., n1, n2, 0., 0.),
        ("timer", "UTC", "UTC", 3600000., 0., 0., 0., n1, n2),
        ("time-short", "UTC", "UTC", 5000., 6000., 0., 120., 0., 0.),
        ("timer", "UTC", "UTC", 5000., 0., 0., 0., 0., 7200000.),
        ("timer", "UTC", "UTC", 5000., 0., -0., 0., 0., 0.),
        ("timer", "UTC", "UTC", 5000., 0., 0., 0., -0., 0.),
        ("timer", "UTC/0/0", "UTC", 36000000., 0., 0., 0., 0., 0.),
        (
            "timer",
            "UTC/2.5/-1",
            "UTC",
            36000000.,
            0.,
            0.,
            2.5,
            0.,
            -1.,
        ),
        (
            "timer",
            "UTC/2.50/-1",
            "UTC",
            36000000.,
            0.,
            0.,
            2.5,
            0.,
            -1.,
        ),
    ] {
        cases.push((true, (at, "time", Some(0.), fmt, offset), epoch, zone));
        cases.push((false, (next, "-", None, "-", off2), epoch2, next_zone));
        if zone != next_zone {
            cases.push((false, (3600001., "-", None, "-", off2), epoch2, next_zone));
        }
    }
    // Isolate datetime changes, transitions across NaN and the widest
    // calendar label. A retag records both writes before staging once.
    cases.extend([
        (true, (0., "time", Some(0.), "date-long", 0.), 0., "UTC"),
        (false, (0., "-", Some(0.), "-", 0.), 0., "UTC"),
        (false, (0., "-", Some(86_400_000.), "-", 0.), 0., "UTC"),
        (true, (0., "time", Some(0.), "time-short", n1), 0., "UTC"),
        (false, (0., "-", None, "-", 120.), 0., "UTC"),
        (false, (0., "-", None, "-", n2), 0., "UTC"),
        (
            true,
            (0., "time", Some(1_695_600_000_000.), "date-full", 0.),
            0.,
            "UTC",
        ),
        (
            true,
            (0., "time", Some(1_695_686_400_000.), "date-full", 0.),
            0.,
            "UTC",
        ),
        (
            true,
            (0., "time", Some(1_695_772_800_000.), "date-full", 0.),
            0.,
            "UTC",
        ),
        (
            true,
            (0., "time", Some(1_695_859_200_000.), "date-full", 0.),
            0.,
            "UTC",
        ),
        (
            true,
            (3_599_000., "time", Some(3_600_000.), "countdown", 0.),
            0.,
            "UTC",
        ),
        (false, (0., "retag", None, "-", 0.), 0., "UTC"),
        (true, (0., "time", Some(0.), "timer", 0.), 0., "UTC"),
        (false, (3_600_000., "retag", None, "-", 0.), 0., "UTC"),
    ]);
    for (fresh, (at, tag, dt, fmt, offset), epoch, zone) in cases {
        if fresh {
            live = LiveTimes::default();
        }
        ctx.epoch_at_zero = epoch;
        ctx.time_zone = zone.into();
        ctx.utc_offset = offset;
        let (next, changed) = core
            .turn(|turn| {
                if tag == "retag" {
                    turn.set_string_property(id, StringProperty::SemanticTag, "span")?;
                    turn.set_string_property(id, StringProperty::SemanticTag, "time")?;
                } else if tag != "-" {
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
            "CLOCK stage {} {} {zone} {} {} {tag} {} {fmt} {} {} {} {} {} {} {}",
            u8::from(fresh),
            epoch.to_bits(),
            node.map_or(0, |n| n.duration_shape),
            at.to_bits(),
            dt.map_or("-".into(), |x| x.to_bits().to_string()),
            offset.to_bits(),
            u8::from(changed),
            live.nodes.len(),
            live.due()
                .map(|x| if x.is_nan() { f64::NAN } else { x })
                .map_or("-".into(), |x| x.to_bits().to_string()),
            hex(node.and_then(|n| n.text.as_ref())),
            hex(node.and_then(|n| n.reserve.as_ref())),
            u8::from(live.has_text(id))
        );
    }
}

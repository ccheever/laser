#[test]
fn cp_clock_probe_live() {
    use exact_core::{
        scene_delta::{columns, Operand, StringProperty},
        CoreSession,
    };
    static LINK: columns::Link = columns::link(|_, _| {});
    let facts = exact_core_data::host_facts::HostFacts {
        epoch_at_zero: 42.,
        utc_offset: -50.,
        locale: "ab".into(),
        time_zone: "c".into(),
        ..Default::default()
    };
    let live = LiveTimes::default();
    let ctx = TimeContext::default();
    let mut other = ctx.clone();
    println!("PROBE equal {}", ctx == other);
    other.utc_offset = -0.;
    println!("PROBE signed zero {}", ctx == other);
    other.utc_offset = f64::NAN;
    println!("PROBE nan {}", other == other);
    let mut long = ctx.clone();
    long.locale = "x".repeat(65536);
    other = long.clone();
    other.locale.push('x');
    println!("PROBE long eq {} {}", long == long, long == other);
    let mut slash = ctx.clone();
    slash.locale = "x/y".into();
    slash.time_zone = "z".into();
    let mut split = slash.clone();
    split.locale = "x".into();
    split.time_zone = "y/z".into();
    println!("PROBE split {} {}", slash == split, slash == slash);
    let request = TimeRequest {
        datetime: 0.,
        now: 0.,
        format: "timer",
        locale: "en",
        time_zone: "UTC",
        utc_offset: 0.,
    };
    println!(
        "PROBE context {:?} {:?} {:?} {:?} {:?}",
        ctx,
        live.context,
        TimeContext::from_host_facts(&facts),
        instant(0.),
        english(&request)
    );
    let mut core = CoreSession::new(1);
    let mut names = exact_core::scene_names::Names::default();
    let id = core.turn(|turn| turn.create_text("")).unwrap();
    names.show(id, false).unwrap();
    let (next, changed) = core
        .turn(|turn| {
            turn.set_string_property(id, StringProperty::SemanticTag, "time")?;
            turn.set_column(
                &LINK,
                id,
                PropId::Datetime as u16,
                columns::Kind::Float,
                Some(Operand::Number(0.)),
            )?;
            turn.set_column(
                &LINK,
                id,
                PropId::TimeFormat as u16,
                columns::Kind::Str,
                Some(Operand::Text("timer")),
            )?;
            live.stage(turn, &mut names, 0., &ctx)
        })
        .unwrap();
    println!(
        "PROBE live {:?} {:?} {:?}",
        changed,
        next.due(),
        next.has_text(id)
    );
    let mut sample = next.clone();
    let mut wide = ctx.clone();
    wide.time_zone = "x".repeat(65530);
    for (at, suffix) in [
        (5000., ""),
        (36000000., "/0/0"),
        (0., ""),
        (3600000., ""),
        (0., "z"),
    ] {
        wide.time_zone.truncate(65530);
        wide.time_zone.push_str(suffix);
        let (s, changed) = core
            .turn(|turn| sample.stage(turn, &mut names, at, &wide))
            .unwrap();
        println!("PROBE long {changed} {:?} {:?}", s.due(), s.has_text(id));
        sample = s;
    }
    wide.time_zone = "x".repeat(131072);
    for (at, suffix) in [(5000., 'a'), (0., 'b'), (100., 'b')] {
        wide.time_zone.truncate(131072);
        wide.time_zone.push(suffix);
        // replace_host_facts updates this carrier before settlement.
        sample.context = wide.clone();
        let (s, changed) = core
            .turn(|turn| sample.stage(turn, &mut names, at, &wide))
            .unwrap();
        println!(
            "PROBE replaced {changed} {:?} {:?}",
            s.due(),
            s.has_text(id)
        );
        sample = s;
    }
    for (at, first, second, off1, off2) in [
        (5000., f64::NAN, 5000., 0., 0.),
        (
            3600000.,
            0.,
            0.,
            f64::from_bits(0x7ff8000000000001),
            f64::from_bits(0x7ff8000000000002),
        ),
        (5000., 0., 0., 0., 120.),
    ] {
        let mut sample = next.clone();
        let mut ctx = ctx.clone();
        ctx.utc_offset = off1;
        for t in [at, first, second] {
            let (s, changed) = core
                .turn(|turn| sample.stage(turn, &mut names, t, &ctx))
                .unwrap();
            println!("PROBE stage {changed} {:?}", s.due());
            sample = s;
            ctx.utc_offset = off2;
        }
    }
    let mut bad = ctx.clone();
    bad.utc_offset = 1e30;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        core.turn(|turn| {
            turn.set_column(
                &LINK,
                id,
                PropId::TimeFormat as u16,
                columns::Kind::Str,
                Some(Operand::Text("date-full")),
            )?;
            next.stage(turn, &mut names, 0., &bad)
        })
    }));
    println!(
        "PROBE after overflow {} {:?} {} {:?} {:?}",
        result.is_err(),
        next.due(),
        next.has_text(id),
        next.context,
        names.role(id).is_some()
    );
}

#[test]
fn cp_clock_probe_extremes() {
    for (offset, now, format) in [
        (1e30, 0., "date-full"),
        (f64::INFINITY, 0., "time-medium"),
        (0., f64::INFINITY, "relative"),
        (-1e30, 0., "date-full"),
    ] {
        let q = TimeRequest {
            datetime: 0.,
            now,
            format,
            locale: "en-US",
            time_zone: "UTC",
            utc_offset: offset,
        };
        let result = std::panic::catch_unwind(|| english(&q)).map_err(|e| {
            e.downcast_ref::<&str>()
                .copied()
                .map(String::from)
                .or_else(|| e.downcast_ref::<String>().cloned())
        });
        println!("PROBE overflow {format} {result:?}");
    }
}

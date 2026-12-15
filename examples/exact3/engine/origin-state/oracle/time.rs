use exact_origin_state::time::*;
fn hex(s: &str) -> String {
    let mut b = String::from("b\"");
    for x in s.bytes() {
        b.push_str(&format!("\\x{x:02x}"))
    }
    b.push('"');
    b
}
fn main() {
    let mut plan = exact_plan::builder::PlanBuilder::new(0, 0);
    let num = plan.primitive(exact_plan::TypeKind::Number);
    assert!(!reads_wall_clock(plan.plan()));
    plan.resource("other", "exactTimes", &[], num, None);
    assert!(!reads_wall_clock(plan.plan()));
    plan.resource("clock", "exactTime", &[], num, None);
    assert!(reads_wall_clock(plan.plan()));
    let wall = WallTime {
        epoch_at_zero: 111.,
        utc_offset: -45.,
    };
    assert_eq!(launching(Some(wall), launch_time), wall);
    // Execute identically against the stock package and the adapter.
    assert_eq!(launch_window_name(), "main");
    assert_eq!(agent_seed(None), Ok(1.0));
    let calls = std::cell::RefCell::new(Vec::new());
    let _ = posix_locales(|s| {
        calls.borrow_mut().push(s.to_owned());
        Some("C".into())
    });
    assert_eq!(calls.into_inner(), ["LC_ALL", "LC_ALL"]);
    let outer = Launch {
        place: Some(Place::default()),
        clock: Some(2.0),
        window_name: Some("second".into()),
        rooted: true,
        ..Launch::NONE
    };
    launching_with(outer, || {
        assert_eq!(launch_clock(), 2.0);
        without_launch_time(|| {
            assert_eq!(launch_clock(), 0.);
            assert_eq!(launch_window_name(), "main");
            assert_eq!(launch_place(), Some(Place::default()));
            assert!(!launch_rooted());
        });
        assert_eq!(launch_window_name(), "second");
        assert!(launch_rooted());
        assert_eq!(
            extending_launch(|_| Err("refused".into()), || ()),
            Err("refused".into())
        );
        assert_eq!(launch_clock(), 2.0);
        std::thread::spawn(|| assert_eq!(launch_clock(), 0.))
            .join()
            .unwrap();
    });
    assert_eq!(launch_clock(), 0.);

    let inputs: &[(&str, &str, &str)] = include!("locales.inc");
    for &(all, cat, lang) in inputs {
        let (a, b) = posix_locales(|s| {
            Some(
                match s {
                    "LC_ALL" => all,
                    "LANG" => lang,
                    "LC_MESSAGES" => cat,
                    "LC_TIME" => "",
                    _ => unreachable!(),
                }
                .into(),
            )
        });
        println!(
            "locale {} {} {} {} {}",
            hex(all),
            hex(cat),
            hex(lang),
            hex(&a),
            hex(&b)
        );
    }
    for s in [
        "0",
        "-0",
        "4294967295",
        "4294967296",
        "+17",
        "0.1",
        "NaN",
        "-3",
        "01",
        " 1",
        "1e2",
        "",
        "1.00000000000000001",
    ] {
        let t = format!("en-US\0Europe/Berlin\0{s}\0fr-FR\0ignored");
        let p = Place::launched(&t);
        println!(
            "launched {} {}",
            hex(&t),
            p.map_or(u64::MAX, |p| p.seed.to_bits())
        );
        println!(
            "seed {} {}",
            hex(s),
            agent_seed(Some(s.into())).map_or(1u64 << 32, |x| x as u64)
        );
    }
    for p in [
        Place::default(),
        Place {
            locale: String::new(),
            ..Default::default()
        },
        Place {
            seed: SEED_LIMIT,
            ..Default::default()
        },
        Place {
            seed: 0.5,
            ..Default::default()
        },
        Place {
            locale: "a".repeat(64),
            ..Default::default()
        },
        Place {
            locale: "a".repeat(65),
            ..Default::default()
        },
        Place {
            time_zone: "Etc/GMT+2".into(),
            ..Default::default()
        },
    ] {
        println!(
            "place {} {} {} {}",
            hex(&p.locale),
            hex(&p.time_zone),
            p.seed.to_bits(),
            p.validate().is_ok()
        );
    }
    for name in FIELDS.iter().copied().chain(["", "other"]) {
        let w = WallTime {
            epoch_at_zero: 1.,
            utc_offset: 2.,
        };
        let p = Place {
            locale: "3".into(),
            format_locale: "4".into(),
            time_zone: "6".into(),
            seed: 7.,
        };
        let value = w.field(name).or_else(|| p.field(name));
        let x = match value {
            Some(exact_plan::Value::Number(n)) => n as u32,
            Some(v) => v.as_str().unwrap().parse().unwrap(),
            None => 0,
        };
        println!("field {} {}", hex(name), x);
    }
    for x in [0., MAX_CLOCK_MS, MAX_CLOCK_MS + 1., -1., f64::NAN] {
        let current = launching_with(
            Launch {
                clock: Some(x),
                ..Launch::NONE
            },
            current_launch,
        );
        println!("clock {} {}", x.to_bits(), current.clock.is_some());
    }
}

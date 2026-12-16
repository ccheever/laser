#[test]
fn ao_samples_product() {
    let plan = startup_tests::clock_fixture(startup_tests::CLOCK_FIXTURE);
    let expected = ClockEntries::for_plan(&plan.plan);
    for selection in [false, true] {
        for flags in 0..8 {
            for archive in [false, true] {
                let links = CollectionLinks::for_admitted_plan(&plan.plan);
                let opened = CollectionPlan::decode(&plan.envelope, Admission::Open).unwrap();
                let mut product =
                    Product::new(startup_tests::listing(), ClockEntries::from_bits(flags));
                product.wakes = archive;
                let selected = if selection {
                    links.select(opened)
                } else {
                    Err(String::new())
                };
                let ok = select_product(selected, "notes", std::path::Path::new("notes"), product)
                    .is_ok();
                println!(
                    "AO start {selection} {flags} {} {archive} {ok}",
                    expected.bits()
                );
            }
        }
    }
    for (app, name) in [
        ("ab", "c"),
        ("a", "bc"),
        ("com.exact.notes", "notes"),
        ("é", "筆記"),
        (&plan.plan.plan().app_id, &plan.plan.declaration().name),
    ] {
        let key = collection_partition(app, name);
        println!(
            "AO partition {} {} {} {}",
            crate::hex(app.as_bytes()),
            crate::hex(name.as_bytes()),
            key as u64,
            key >> 64
        );
    }
    unsafe {
        let raw = create_links(0);
        let mut prev = 1;
        for action in [6, 5, 0, 1, 0, 6] {
            match action {
                6 => exact_origin_links_list_seek(raw),
                5 => exact_origin_links_lists(raw),
                0 => exact_origin_links_requests(raw),
                _ => exact_origin_links_requests_account(raw),
            }
            let r = &(*raw.cast::<Product>()).links;
            let bits = r.open_at_creation as u32
                | (r.requests as u32) << 2
                | (r.account_requests as u32) << 3
                | (r.lists as u32) << 4
                | (r.list_seek as u32) << 5
                | (r.row_pairs.is_some() as u32) << 9;
            println!("AO registry {prev} {action} {bits}");
            prev = bits;
        }
        drop(Product::take(raw));
    }
}
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn ao_samples_binding() {
    for flags in [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 128, 248, 255] {
        let product = unsafe { Product::take(create_links(flags)) };
        let answer = product.clock.bits()
            | (product.wakes as u8) << 3
            | (product.links.open_at_creation as u8) << 4;
        println!("AO binding {flags} {} {answer}", cfg!(feature = "timer"));
    }
}

// Exercise the wall-only opener with independently observable launch,
// date and elapsed samples. The same probe runs on stock and mixed builds.
#[test]
fn ao_samples_wall_launch() {
    use exact_engine_api::{Metrics, DEFAULT_VIEWPORT};
    use exact_origin_state::time::{launching_with, Launch};
    struct Measure;
    impl exact_engine_api::Platform for Measure {
        fn measure(&self, _: &str, size: f32, _: f32) -> Metrics {
            Metrics {
                width: size,
                height: size,
                baseline: size,
            }
        }
    }
    let app = startup_tests::clock_fixture(
        &startup_tests::CLOCK_FIXTURE.replace("sampled = performanceNow()", "sampled = 1"),
    );
    let mut engine = Collecting::new_selected(
        &app.envelope,
        1,
        Box::new(Measure),
        DEFAULT_VIEWPORT,
        CollectionLinks::for_admitted_plan(&app.plan),
        Origin {
            app_id: app.plan.plan().app_id.clone(),
            epoch: 1,
            draws: Draws::Live(Box::new(|| [0; 16])),
        },
    )
    .unwrap();
    let launch = Launch {
        clock: Some(73.),
        ..Launch::NONE
    };
    let mut sampled = false;
    launching_with(launch, || {
        clock::open_wall(&mut engine, "/", || {
            sampled = true;
            (std::time::UNIX_EPOCH + Duration::from_secs(10), 27.)
        })
    })
    .unwrap();
    assert!(sampled);
    assert_eq!(
        engine.wall_time().epoch_at_zero.to_bits(),
        9_900f64.to_bits()
    );
}

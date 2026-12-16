// Compare the same descriptors Apple loads, difftest boots and the CLI
// admits. No generated Rust bindings or machine addresses are frozen.
use cl_abi::peer::{arm, ffi, finish};
use exact_core_link as stock;
use exact_core_plan::{self as cp, host_facts::HostFacts, StyleColumn as C};
use exact_plan::Plan;
const COLUMNS: [C; 6] = [C::Web, C::Ios, C::Mac, C::Neutral, C::Material, C::Terminal];

fn products() {
    let mut checked = 0;
    for col in COLUMNS {
        for host in COLUMNS {
            for images in [false, true] {
                let links = if images {
                    stock::dynamic_images(col)
                } else {
                    stock::dynamic(col)
                };
                let h = links.in_column(host);
                let bound = cp::UNREAD_ROWS | cp::GUARD_CALLS;
                let mut words = [0; 11];
                assert!(ffi::cl_peer_product(col as u32, host as u32, images, &mut words).unwrap());
                assert_eq!(
                    words,
                    [
                        h.property_mask,
                        h.style_column.unwrap() as u32,
                        h.selection(),
                        links.style_column.unwrap() as u32 + 1,
                        bound | if images { cp::IMAGES } else { 0 },
                        bound | cp::IMAGES | cp::COMPONENTS,
                        cp::GUARD_CALLS | cp::DISPLAY_TOGGLE | cp::OPTIONAL_DISPLAY,
                        h.data.is_some() as u32,
                        h.routes.is_some() as u32,
                        h.regions.is_some() as u32,
                        col as u32 + 1 + 6 * u32::from(images)
                    ]
                );
                arm("peer_product");
                let used =
                    ffi::cl_peer_product(col as u32, host as u32, images, &mut words).unwrap();
                assert!(finish() && !used);
                checked += 1;
            }
        }
    }
    println!("peer_products={checked}");
}

fn checks(p: &Plan) -> usize {
    let mut checked = 0;
    for (name, host, op) in [
        ("ios", 1, 3),
        ("macos", 2, 4),
        ("android", 3, 5),
        ("preview", 0, 6),
    ] {
        let col = if name == "ios" { C::Ios } else { C::Web };
        for flags in 0..16 {
            let (preview, origin, classify, clipboard) = (
                flags & 1 != 0,
                flags & 2 != 0,
                flags & 4 != 0,
                flags & 8 != 0,
            );
            if preview && name != "preview" {
                continue;
            }
            let accounts = preview && origin && classify;
            let mut descriptor = 0;
            let mut paint = cp::UNREAD_ROWS | cp::GUARD_CALLS;
            let links = if preview {
                let tabs: Vec<_> = p.routes.iter().map(|r| u8::from(r.tab)).collect();
                descriptor =
                    cl_abi::ffi::cl_development(stock::dynamic(col).property_mask, &tabs, accounts)
                        .unwrap();
                stock::development(p, col, accounts)
            } else {
                paint |= cp::IMAGES;
                stock::dynamic_images(col).with_clipboard_writer(!origin && clipboard)
            };
            let mut words = [0; 8];
            let mut invoke = || {
                ffi::cl_peer_check(
                    name.as_bytes(),
                    0,
                    preview,
                    origin,
                    classify,
                    clipboard,
                    descriptor,
                    &mut words,
                )
                .unwrap()
            };
            arm("peer_check");
            assert!(!invoke() && finish());
            assert!(invoke());
            assert_eq!(
                words,
                [
                    host,
                    if preview || !origin { 2 } else { op },
                    links.property_mask,
                    links.style_column.unwrap() as u32,
                    links.selection(),
                    paint,
                    u32::from(accounts),
                    1 + u32::from(preview)
                ]
            );
            checked += 1;
        }
    }
    checked
}
fn outcome(v: Result<cp::Session, String>) -> Result<(u64, Option<HostFacts>), String> {
    v.map(|session| (session.now().to_bits(), session.host_facts().cloned()))
}
fn main() {
    products();
    let basic = contract::compile("component App:\n  view:\n    text \"hi\"\n").unwrap();
    let tabs=contract::compile("routes nav\n  tab home \"/\"\n  tab cart \"/cart\"\n  notfound\ncomponent App\n  view\n    main\n      text top(nav).url\n").unwrap();
    println!("peer_checks={}", checks(&basic) + checks(&tabs));
    let mut boots = 0;
    let mut refused = 0;
    let mut retained = 0;
    let discard = std::env::args().any(|s| s == "--discard");
    let clock=contract::compile("type Clock = { epochAtZero: number }\ncomponent App:\n  resource wall = exactTime() as shape Clock\n  view:\n    text wall.epochAtZero\n").unwrap();
    for p in [&basic, &tabs, &clock] {
        for col in COLUMNS {
            for now in [0., 0.5, -1., f64::INFINITY] {
                for has in [false, true] {
                    let facts = has.then(|| HostFacts {
                        epoch_at_zero: 12345.,
                        utc_offset: -120.,
                        seed: 9.,
                        locale: "fr".into(),
                        ..HostFacts::default()
                    });
                    let reference = || {
                        outcome(stock::boot_at_with_facts(
                            p,
                            1,
                            Default::default(),
                            "/",
                            now,
                            col,
                            facts.clone(),
                        ))
                    };
                    let candidate = || {
                        outcome(cl_mixed::boot_at_with_facts(
                            p,
                            1,
                            Default::default(),
                            "/",
                            now,
                            col,
                            facts.clone(),
                        ))
                    };
                    let expected = reference();
                    assert_eq!(candidate(), expected);
                    if matches!(&expected,Ok((_,Some(f))) if Some(f)==facts.as_ref()) {
                        retained += 1;
                    }
                    refused += usize::from(expected.is_err());
                    arm("peer_boot");
                    let changed = candidate();
                    let observed = if discard { reference() } else { changed };
                    if !finish() || observed == expected {
                        println!("K calls missing boot_at_with_facts");
                        std::process::exit(42);
                    }
                    boots += 1;
                }
            }
        }
    }
    assert!(refused > 0 && refused < boots && retained > 0);
    println!("peer_boots={boots} peer_errors={refused} peer_facts={retained}");
}

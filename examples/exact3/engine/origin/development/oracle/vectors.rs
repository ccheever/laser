// A Cargo example in a private copy of the unmodified crate.
use exact_core_engine::{Compiled, CoreEngine, HostInputs};
use exact_engine_api::{Answered, Engine, Metrics, Platform, Question, DEFAULT_VIEWPORT};
use exact_engine_origin::{
    development_plan, notebook_write_stamps, CollectionLinks, PlainPlatform,
};
use exact_engine_origin::{Collecting, Origin};
use exact_engine_origin_development::Development;
use exact_engine_origin_development::{application_style_trace, compiled_with_application};
use exact_origin_state::Draws;
use exact_plan::collection::{Admission, CollectionPlan};
use std::fmt::Write;
use std::fs;
use std::path::Path;

include!("fixtures.inc");

fn origin() -> Origin {
    Origin {
        app_id: "dev.exact.notes".into(),
        epoch: 1,
        draws: Draws::Live(Box::new(|| [1; 16])),
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(&mut s, "{b:02x}").unwrap();
    }
    s
}

fn pair(name: &str, a: &[u8], b: &[u8], accepted: bool) {
    println!("pair\t{name}\t{}\t{}\t{accepted}", hex(a), hex(b));
}

fn open_case(
    app: &contract::CompiledCollection,
    name: &str,
    entry: &str,
    id: &str,
    session: u64,
) -> Result<Collecting, String> {
    let who = Origin {
        app_id: id.to_string(),
        ..origin()
    };
    let selection = || {
        let plan = development_plan(&app.envelope, Admission::Open).unwrap();
        CollectionLinks::for_admitted_plan(&plan)
            .select(plan)
            .unwrap()
    };
    let result = match entry {
        "compiled" => Collecting::compiled(app, session, who),
        "selected" => Collecting::compiled_selected(app, session, who, selection()),
        "test" | "normal" => {
            compiled_with_application(app, session, who, selection(), entry == "test")
        }
        _ => unreachable!(),
    };
    let plan = development_plan(&app.envelope, Admission::Open).unwrap();
    let observed = result.as_ref().map(|e| e.engine().session());
    let d = plan.declaration();
    let flags = [
        d.has_mapped_fields(),
        d.has_composite_key(),
        d.is_in_served_order(),
        d.has_projected_order(),
        plan.paging().is_some(),
        notebook_write_stamps(&plan),
        d.served.is_some(),
    ];
    let facts: u32 = flags
        .iter()
        .enumerate()
        .map(|(i, &b)| u32::from(b) << i)
        .sum();
    let accounts = plan.needs_account_classification();
    let selected = CollectionLinks::for_admitted_plan(&plan)
        .select(plan)
        .is_ok();
    println!("open\t{name}\t{entry}\t{session}\t{facts}\t{selected}\t{accounts}\t{observed:?}");
    result
}

fn find(engine: &mut Collecting, test_id: &str) -> u32 {
    let Ok(Answered::Node(Some(node))) = engine.sync(Question::Find {
        test_id: test_id.into(),
    }) else {
        panic!("missing {test_id}")
    };
    node
}

fn sessions(app: &contract::CompiledCollection) {
    for built in [8, 7] {
        let inner = |plan, _: &CollectionPlan| {
            let host = HostInputs {
                viewport: DEFAULT_VIEWPORT,
                platform: Box::new(PlainPlatform(Box::new(Fixed))),
                column: exact_core_plan::StyleColumn::Web,
            };
            CoreEngine::new(plan, built, host)
        };
        let result =
            Collecting::opened(&app.envelope, 7, DEFAULT_VIEWPORT, origin(), inner).map(drop);
        println!("session\t{built}\t7\t{result:?}");
    }
}

fn products(path: &Path) {
    let mapped = PAGED.replace("  order (id)", "  order (id)\n  title from \"/name\"");
    for (name, source) in [
        ("served", PRODUCTS),
        ("paged", PAGED),
        ("mapped_paged", &mapped),
    ] {
        fs::write(path, source).unwrap();
        let app = contract::compile_path_collection_mapped(path).unwrap();
        let id = if name == "served" {
            "dev.exact.products"
        } else {
            "dev.exact.notes"
        };
        let mut engine = open_case(&app, name, "compiled", id, 7).unwrap();
        if name == "served" {
            engine.open("/").unwrap();
            let node = find(&mut engine, "items");
            let running = engine
                .engine()
                .read_development(|p, _| Ok(p.encode()))
                .unwrap();
            let again = Collecting::running_plan(&app.envelope).unwrap().encode();
            let answer = engine.style_trace(node, "height");
            pair(name, &running, &again, answer.is_ok());
            println!("answer\t{name}\t{answer:?}");
        } else {
            let inner = |plan, _: &CollectionPlan| {
                let compiled = Compiled::mapped(plan, &app.map, app.directory.clone())?;
                CoreEngine::compiled(&compiled, 7)
            };
            let opened =
                Collecting::opened(&app.envelope, 7, DEFAULT_VIEWPORT, origin(), inner).unwrap();
            for mut page in [engine, opened] {
                let counts = page.page_counts().unwrap();
                page.open("/").unwrap();
                let work = page.take_work();
                let urls: Vec<_> = work.iter().map(|item| &item.url).collect();
                println!("pages\t{}\t{}\t{urls:?}", counts.requests, counts.commits);
            }
        }
    }
}

fn main() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    fs::write(&path, NOTES).unwrap();
    let mut app = contract::compile_path_collection_mapped(&path).unwrap();
    let vp = DEFAULT_VIEWPORT;
    println!(
        "viewport\t{}\t{}\t{}",
        vp.width.to_bits(),
        vp.height.to_bits(),
        vp.font.to_bits()
    );
    let id = "dev.exact.notes";
    let mut mapped = open_case(&app, "mapped", "compiled", id, 7).unwrap();
    mapped.open("/").unwrap();
    let mut bare = Collecting::new(
        &app.envelope,
        7,
        Box::new(Fixed),
        DEFAULT_VIEWPORT,
        origin(),
    )
    .unwrap();
    bare.open("/").unwrap();
    for engine in [mapped, bare] {
        let scene = engine.engine().scene();
        println!(
            "scene\t{:?}",
            scene
                .iter()
                .map(|m| (&m.test_id, m.node))
                .collect::<Vec<_>>()
        );
    }
    sessions(&app);
    for (entry, number) in [("normal", 0), ("selected", u64::MAX), ("test", 1 << 32)] {
        let result = open_case(&app, entry, entry, id, number);
        if number == 0 {
            assert_eq!(
                result.err().unwrap(),
                "session or generation is zero; supply nonzero identities"
            );
        } else {
            result.unwrap();
        }
    }
    let mut engine = open_case(&app, "notes", "compiled", id, 7).unwrap();
    println!(
        "failure\tunopened\t15\t{:?}",
        engine.style_trace(1, "opacity").unwrap_err()
    );
    engine.open("/").unwrap();
    let running = engine
        .engine()
        .read_development(|plan, _| Ok(plan.encode()))
        .unwrap();
    let column = find(&mut engine, "column");
    println!(
        "failure\tproperty\t20\t{:?}",
        application_style_trace(&mut engine, column, "unknown").unwrap_err()
    );
    println!(
        "failure\tnode\t20\t{:?}",
        engine.style_trace(u32::MAX, "opacity").unwrap_err()
    );
    for (name, source) in [
        ("notes", NOTES.into()),
        ("changed", NOTES.replace("opacity=0.5", "opacity=0.25")),
    ] {
        fs::write(&path, source).unwrap();
        let app = contract::compile_path_collection_mapped(&path).unwrap();
        let again = Collecting::running_plan(&app.envelope).unwrap().encode();
        let answer = engine.style_trace(column, "opacity");
        pair(name, &running, &again, answer.is_ok());
        println!("answer\t{name}\t{answer:?}");
    }

    fs::write(
        &path,
        "component Wrong:\n  view:\n    text \"No collection\"\n",
    )
    .unwrap();
    let bad = engine.style_trace(column, "opacity").unwrap_err();
    println!(
        "failure\tcompile\t16\t{:?}",
        bad.replace(
            dir.path().canonicalize().unwrap().to_str().unwrap(),
            "<dir>"
        )
    );
    fs::write(&path, NOTES).unwrap();
    println!(
        "answer\tretry\t{:?}",
        application_style_trace(&mut engine, column, "opacity").unwrap()
    );
    app.envelope.clear();
    let invalid = Collecting::compiled(&app, 7, origin()).err().unwrap();
    println!("invalid\t{invalid:?}");
    products(&path);
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../contract/tests/fixtures/account/app.contract");
    let account = contract::compile_path_collection_mapped(&fixture).unwrap();
    for entry in ["normal", "test"] {
        let name = format!("account_{entry}");
        let _answer = open_case(&account, &name, entry, "com.exact.notebook", 7);
    }

    for (i, (a, b)) in [
        ("", ""),
        ("", "x"),
        ("x", ""),
        ("x", "x"),
        ("x", "y"),
        ("x", "xy"),
        ("xy", "x"),
    ]
    .iter()
    .enumerate()
    {
        pair(&format!("edge{i}"), a.as_bytes(), b.as_bytes(), a == b);
    }
    let mut seed = 0x781afb29u32;
    for i in 0..24 {
        let a: Vec<u8> = (0..i * 3 + 1)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let mut b = a.clone();
        let j = match i % 4 {
            0 => 0,
            1 => a.len() - 1,
            _ => seed as usize % a.len(),
        };
        if i % 4 != 3 {
            b[j] ^= 1;
        }
        pair(&format!("random{i}"), &a, &b, a == b);
    }
}

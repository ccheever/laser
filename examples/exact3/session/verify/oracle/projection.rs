use crate::key as original;
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::Engine;
use serde_json::json;
use std::collections::BTreeMap;
#[allow(dead_code)]
mod k {
    include!("adapter/key.rs");
}

fn compare(compiled: &Compiled, url: &str) {
    let mut a = CoreEngine::compiled(compiled, 1).unwrap();
    let mut b = CoreEngine::compiled(compiled, 1).unwrap();
    for u in ["/", url] {
        a.open(u).unwrap();
        b.open(u).unwrap();
        let s = original::Schema::of(compiled.plan()).read(&mut a);
        let t = k::Schema::of(compiled.plan()).read(&mut b);
        assert_eq!(s.as_ref().unwrap().visible(), t.as_ref().unwrap().visible());
        let writes = || {
            [
                ("nav".into(), "x".into()),
                ("a".into(), "1".into()),
                ("a".into(), "2".into()),
            ]
            .into_iter()
        };
        let want =
            original::observe(u.into(), s, writes(), Default::default(), "nav", vec![]).unwrap();
        let got = k::observe(u.into(), t, writes(), Default::default(), "nav", vec![]).unwrap();
        assert_eq!(format!("{want:?}"), format!("{got:?}"));
    }
}

fn app() -> Compiled {
    let app = std::path::Path::new(env!("RUST_TREE"))
        .join("session/verify/tests/apps/image-routes/app.contract");
    Compiled::new(&app).unwrap()
}

fn state_cases() {
    let methods = ["GET", "POST", "GET", "A", "Å", "A\0", "GET"];
    let mut seed = 991076u64;
    for i in 0..512 {
        let mut writes = vec![];
        let mut work = BTreeMap::new();
        for j in 0..i % 19 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let choose = |a: u64| methods[(a % 7) as usize].to_string();
            let (a, b, c, d) = (
                choose(seed),
                choose(seed >> 8),
                choose(seed >> 16),
                seed.to_le_bytes()[..(seed % 9) as usize].to_vec(),
            );
            writes.push((a.clone(), b.clone()));
            work.insert(j, (a, b, c, d));
        }
        let router = if i % 2 == 1 { "POST" } else { "" };
        let provider = (i % 3 != 0).then_some(&[1, 255, 0][..]);
        let want = original::observe_with_provider(
            "u".into(),
            Err("unread".into()),
            writes.clone().into_iter(),
            work.clone(),
            provider,
            router,
            vec![1],
        )
        .unwrap();
        let got = k::observe_with_provider(
            "u".into(),
            Err("unread".into()),
            writes.clone().into_iter(),
            work.clone(),
            provider,
            router,
            vec![1],
        )
        .unwrap();
        assert_eq!(format!("{want:?}"), format!("{got:?}"));
        if i <= 12 {
            let mut slots = BTreeMap::new();
            slots.extend(writes.clone());
            slots.remove(router);
            let text = slots
                .iter()
                .map(|(a, b)| format!("write {a} = {b}\n"))
                .collect::<String>();
            println!("{}", json!(["state", false, writes, router, text]));
            let mut rows = work.values().collect::<Vec<_>>();
            rows.sort();
            let text = rows
                .iter()
                .map(|(a, b, c, d)| format!("work {a} {b} for {c} {d:?}\n"))
                .collect::<String>();
            println!(
                "{}",
                json!([
                    "state",
                    true,
                    work.values().collect::<Vec<_>>(),
                    router,
                    text
                ])
            );
        }
    }
}

pub fn run() {
    assert_eq!(exact_schema::NodeType::Image as u32, 2);
    assert_eq!(
        (exact_scene::flag::PRESSABLE, exact_scene::flag::EDITABLE),
        (1, 2)
    );
    compare(&app(), "/");
    let root = crate::replay::fresh().unwrap();
    let path = root.join("app.contract");
    for row in [
        "text `${i}`",
        "image \"symbol:home\" width=24 height=16 aria-label=`Station ${i}`",
    ] {
        for n in [1, 64] {
            let rows = (0..n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            let source=format!("routes nav\n  home \"/\"\n  details \"/details\"\n\ncomponent App\n  view\n    column\n      for i in [{rows}] key=i\n        {row}\n");
            std::fs::write(&path, source).unwrap();
            compare(&Compiled::new(&path).unwrap(), "/details");
        }
    }
    std::fs::remove_dir_all(root).unwrap();
    state_cases();
    for bytes in [vec![], vec![0], vec![255, 0, 1], (0..=255).collect()] {
        let expected = original::digest(&bytes);
        assert_eq!(expected, k::digest(&bytes));
        println!("{}", json!(["hash", bytes, expected]));
    }
    let mut seed = 8413421u64;
    for i in 0..8192 {
        let mut bits = [0; 4];
        for b in &mut bits {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = (seed >> 32) as u32;
        }
        if i == 0 {
            bits = [0, 0x80000000, 0x7f800000, 0xff800000];
        }
        if i == 1 {
            bits = [1, 0x7f7fffff, 0x7fc00001, 16f32.to_bits()];
        }
        let [x, y, w, h] = bits.map(f32::from_bits);
        let want = format!("image box {x} {y} {w} {h}\n");
        let mut dst = [0; 512];
        let n = vfy::vfy_image(&bits, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], want.as_bytes(), "{bits:?}");
        if i < 6 {
            println!("{}", json!(["image", bits, want]));
        }
    }
    for (op, a, b, c, x, y, z, want) in [
        (11, 0, 0, 0, "", "", "", "the app has no root"),
        (12, 0, 0, 0, "", "", "", "the scene published nothing"),
        (
            13,
            0,
            0,
            0,
            "",
            "",
            "",
            "a node in reading order has no record",
        ),
        (1, 0, 0, 0, "/ab", "", "", "url /ab\nunread false\n"),
        (1, 1, 0, 0, "/x", "", "", "url /x\nunread true\n"),
        (2, 16, 8, 3, "/a#b", "", "", "entry 16 8 /a#b 3\n"),
        (3, 0, 0, 0, "AZ[az@", "", "", "az[az@"),
        (3, 8, 0, 0, "Button", "", "", "image"),
        (3, 16, 0, 0, "", "", "", "absent"),
        (4, 1, 13, 84, "button", "", "", "node 1 13 84 button"),
        (
            5,
            1,
            1,
            0,
            "",
            "a\n",
            "é",
            " Some(\"a\\n\") Some(\"é\") false\n",
        ),
        (5, 0, 1, 1, "", "", "", " None Some(\"\") true\n"),
        (5, 1, 0, 1, "", "a", "", " Some(\"a\") None true\n"),
        (6, 0, 0, 0, "", "", "", "provider []\n"),
        (6, 0, 0, 0, "A\0β", "", "", "provider [65, 0, 206, 178]\n"),
    ] {
        let mut dst = [0; 512];
        let n = vfy::vfy_key_text(
            op,
            a,
            b,
            c,
            x.as_bytes(),
            y.as_bytes(),
            z.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..n as usize], want.as_bytes());
        println!("{}", json!(["text", op, a, b, c, x, y, z, want]));
    }
    eprintln!("key plans 5 state 512 boxes 8192");
}

pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let compiled = app();
    let mut a = CoreEngine::compiled(&compiled, 1).unwrap();
    let mut b = CoreEngine::compiled(&compiled, 1).unwrap();
    a.open("/").unwrap();
    b.open("/").unwrap();
    let r = original::Schema::of(compiled.plan());
    let t = k::Schema::of(compiled.plan());
    let mut measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..64 {
            let data = || [("a".into(), "old".into()), ("a".into(), "new".into())].into_iter();
            let h = if laser {
                k::observe(
                    "/".into(),
                    t.read(&mut b),
                    data(),
                    Default::default(),
                    "nav",
                    vec![],
                )
                .unwrap()
                .key
            } else {
                original::observe(
                    "/".into(),
                    r.read(&mut a),
                    data(),
                    Default::default(),
                    "nav",
                    vec![],
                )
                .unwrap()
                .key
            };
            black_box(h);
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    eprintln!(
        "key observed_k={} observed_rust={} state_bytes=8 state_cuts=40 order=8",
        std::mem::size_of::<k::Observed>(),
        std::mem::size_of::<original::Observed>()
    );
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("key {r} {k} {}", measure(false));
    }
}

#![allow(dead_code)]
use std::os::unix::ffi::OsStrExt;
use toml::{Table, Value};
mod k {
    include!(env!("BINDINGS"));
}

fn validate(e: &[u32], t: &[u8], root: u32, v: &Value) {
    let mut view = [0; 12];
    for (kind, want) in [
        (1, v.is_table()),
        (5, v.is_array()),
        (7, v.as_integer().is_some()),
        (9, v.as_bool().is_some()),
        (14, v.as_str().is_some()),
    ] {
        assert_eq!(k::base_toml_view(e, root, kind, &mut view).unwrap(), want);
    }
    assert!(k::base_toml_view(e, root, 0, &mut view).unwrap());
    let mut n = view[10];
    let mut last = 0;
    match v {
        Value::Table(m) => {
            assert_eq!(view[8] as usize, m.len());
            assert_eq!(n == 0, m.is_empty());
            for ((key, item), (name, val)) in m.iter().zip(m.keys().zip(m.values())) {
                assert_eq!((key, item), (name, val));
                assert_ne!(n, 0);
                assert_eq!(
                    k::base_toml_at(e, t, root, key.as_bytes(), false, 0, 2, &mut []).unwrap(),
                    n as i64
                );
                assert_eq!(k::base_toml_get(e, t, root, key.as_bytes()).unwrap(), n);
                let a = e[n as usize + 2] as usize;
                assert_eq!(key.as_bytes(), &t[a..a + e[n as usize + 4] as usize]);
                assert_eq!(e[n as usize + 1], root);
                validate(e, t, n, item);
                last = n;
                n = e[n as usize + 11];
            }
        }
        Value::Array(a) => {
            assert_eq!(view[8] as usize, a.len());
            for (idx, item) in a.iter().enumerate() {
                assert_ne!(n, 0);
                assert_eq!(
                    k::base_toml_at(e, t, root, b"", true, idx as u32, 1, &mut []).unwrap(),
                    n as i64
                );
                validate(e, t, n, item);
                last = n;
                n = e[n as usize + 11];
            }
        }
        Value::String(s) => assert_eq!(
            s.as_bytes(),
            &t[view[5] as usize..(view[5] + view[7]) as usize]
        ),
        Value::Integer(i) => assert_eq!(*i, (view[8] as u64 | ((view[9] as u64) << 32)) as i64),
        Value::Boolean(b) => assert_eq!(*b, view[8] != 0),
        _ => panic!("unexpected type"),
    }
    assert_eq!(n, 0);
    assert_eq!(last, e[root as usize + 12]);
}
fn new(e: &mut [u32], t: &[u8], n: u32, key: u32, size: u32, k: u32, a: u32, b: u32) {
    assert_eq!(
        k::base_toml_new(e, t, n, key, size, k, a, b, &mut []).unwrap(),
        16
    )
}
fn check(seed: u64, missing: &[String; 3]) {
    let mut e = [0; 512];
    let mut error = [0; 96];
    let path = format!("dir/é/{seed}");
    let mut t = b"abcdefghijklist".to_vec();
    t.extend(path.as_bytes());
    new(&mut e, &t, 0, 0, 0, 1, 0, 0);
    let mut pairs = vec![];
    let mut nodes = vec![];
    for j in 0..12 {
        let key = ((seed >> ((j * 5) % 64)) % 11) as u32;
        let n = 16 * (1 + j);
        new(&mut e, &t, n, key, 1, 7, seed as u32, j);
        nodes.push(n);
        pairs.push((
            (t[key as usize] as char).to_string(),
            Value::Integer(((seed & 0xffffffff) | ((j as u64) << 32)) as i64),
        ));
    }
    let mut v = Value::Table(Table::from_iter(pairs));
    assert!(k::base_toml_extend(&mut e, &t, 0, &nodes).unwrap());
    validate(&e, &t, 0, &v);
    let x = (seed % 11) as u32;
    let key = &std::str::from_utf8(&t).unwrap()[x as usize..x as usize + 1];
    new(&mut e, &t, 208, x, 1, 9, 1, 0);
    let old = v.as_table_mut().unwrap().insert(key.into(), true.into());
    let prev = k::base_toml_insert(&mut e, &t, 0, 208).unwrap();
    assert_eq!(old.is_some(), prev > 0);
    if let Some(old) = old {
        validate(&e, &t, prev as u32, &old)
    }
    for (name, z) in v.as_table_mut().unwrap().iter_mut() {
        let p =
            k::base_toml_at(&e, &t, 0, name.as_bytes(), false, 0, 0, &mut error).unwrap() as usize;
        assert_ne!(p, 0);
        if let Value::Integer(i) = z {
            *i ^= 1;
            e[p + 8] ^= 1
        }
    }
    *v.get_mut(key).unwrap() = false.into();
    let p = k::base_toml_at(&e, &t, 0, key.as_bytes(), false, 0, 1, &mut error).unwrap() as usize;
    e[p + 8] = 0;
    validate(&e, &t, 0, &v);
    let y = ((seed >> 18) % 11) as usize;
    let k2 = &std::str::from_utf8(&t).unwrap()[y..y + 1];
    let removed = v.as_table_mut().unwrap().remove(k2);
    let dropped = k::base_toml_remove(&mut e, &t, 0, k2.as_bytes()).unwrap();
    assert_eq!(removed.is_some(), dropped > 0);
    if let Some(old) = removed {
        validate(&e, &t, dropped as u32, &old)
    }
    let keep: Vec<_> = v
        .as_table()
        .unwrap()
        .keys()
        .map(|name| ((seed >> (name.as_bytes()[0] - 97)) & 1) as u8)
        .collect();
    v.as_table_mut()
        .unwrap()
        .retain(|name, _| ((seed >> (name.as_bytes()[0] - 97)) & 1) == 1);
    assert!(k::base_toml_retain(&mut e, &t, 0, &keep).unwrap());
    new(&mut e, &t, 224, 11, 4, 5, 0, 0);
    new(&mut e, &t, 240, 0, 0, 14, 15, path.len() as u32);
    new(&mut e, &t, 256, 0, 0, 9, 0, 0);
    assert!(k::base_toml_extend(&mut e, &t, 224, &[240, 256]).unwrap());
    assert_eq!(k::base_toml_insert(&mut e, &t, 0, 224).unwrap(), 0);
    let pv = Value::try_from(std::path::Path::new(&path)).unwrap();
    v.as_table_mut()
        .unwrap()
        .insert("list".into(), Value::from(vec![pv, false.into()]));
    v["list"].as_array_mut().unwrap()[1] = true.into();
    let p = k::base_toml_at(&e, &t, 224, b"", true, 1, 1, &mut error).unwrap() as usize;
    e[p + 8] = 1;
    validate(&e, &t, 0, &v);
    let mut buf = [0; 512];
    let want = toml::to_string(&v).unwrap();
    let got = k::base_toml_render(&e, &t, 0, true, &mut buf).unwrap() as usize;
    assert_eq!(&buf[..got], want.as_bytes());
    for (mode, msg) in missing.iter().enumerate() {
        let mode = mode as u32;
        let code = k::base_toml_at(&e, &t, 0, b"not-here", false, 0, mode, &mut error).unwrap();
        assert_eq!(code, -(msg.len() as i64));
        assert_eq!(&error[..msg.len()], msg.as_bytes());
    }
    t.push(255);
    let bad = std::path::Path::new(std::ffi::OsStr::from_bytes(&t[15..]));
    let msg = Value::try_from(bad).unwrap_err().to_string();
    assert_eq!(
        k::base_toml_new(
            &mut e,
            &t,
            272,
            0,
            0,
            14,
            15,
            t.len() as u32 - 15,
            &mut error
        )
        .unwrap(),
        -(msg.len() as i64)
    );
    assert_eq!(&error[..msg.len()], msg.as_bytes());
}
fn literal(seed: u64) {
    let label = format!("exact-apple-world-table-{seed}");
    let name = label.as_str();
    let manifest = toml::toml! {
    [workspace]
    [package]
    name=name
    version="0.1.0"
    edition="2021"
    publish=false
    [lib]
    path="lib.rs"
    crate-type=["staticlib"]
    [profile.release]
    overflow-checks=true
    panic="unwind"
    codegen-units=1
    };
    let doc=format!("[workspace]\n[package]\nname='{label}'\nversion='0.1.0'\nedition='2021'\npublish=false\n[lib]\npath='lib.rs'\ncrate-type=['staticlib']\n[profile.release]\noverflow-checks=true\npanic='unwind'\ncodegen-units=1");
    let mut e = [0; 512];
    let mut t = [0; 512];
    assert!(k::base_toml_sorted(doc.as_bytes(), &mut e, &mut t).unwrap() > 0);
    validate(&e, &t, 0, &Value::Table(manifest));
}
fn panic_text(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let err = std::panic::catch_unwind(f).unwrap_err();
    if let Some(msg) = err.downcast_ref::<&str>() {
        return msg.to_string();
    }
    *err.downcast::<String>().unwrap()
}
fn main() {
    let mut node = [0; 16];
    for (low, expected) in [(0, 16), (1, 16), (2, 0)] {
        assert_eq!(k::base_toml_new(&mut node, b"", 0, 0, 0, 9, low, 0, &mut []).unwrap(), expected);
    }
    assert_eq!(node[8], 1);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let missing = [
        String::new(),
        panic_text(|| {
            let _ = &Value::Table(Table::new())["absent"];
        }),
        panic_text(|| {
            let _ = &Table::new()["absent"];
        }),
    ];
    assert_eq!(
        missing[1],
        panic_text(|| {
            Value::Table(Table::new())["absent"] = false.into();
        })
    );
    assert_eq!(
        missing[2],
        panic_text(|| {
            Table::new()["absent"] = false.into();
        })
    );
    std::panic::set_hook(hook);
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 0x9045u64;
    for _ in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        check(seed, &missing);
        literal(seed)
    }
    println!("maps, path conversion and manifest literals {n} mismatch 0")
}

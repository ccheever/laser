use super::*;
fn compare(name: &str, bytes: &[u8], exec: bool, emit: bool) {
    let mut builder = tar::Builder::new(Vec::new());
    let result = append(&mut builder, name, bytes, exec);
    let mut actual = Vec::new();
    let ours = driver::append_record(&mut actual, name, bytes, exec, false);
    if let Err(e) = result {
        let other = ours.unwrap_err();
        assert_eq!(
            (e.code, &e.reason, &e.remedy),
            (other.code, &other.reason, &other.remedy)
        );
        if emit {
            println!("{}", json!(["tar_error", name, e.reason]));
        }
        return;
    }
    ours.unwrap();
    let expected = builder.into_inner().unwrap();
    driver::append_record(&mut actual, "", &[], false, true).unwrap();
    if expected != actual {
        let bad = expected
            .iter()
            .zip(&actual)
            .enumerate()
            .filter(|(_, (x, y))| x != y)
            .take(12)
            .collect::<Vec<_>>();
        panic!(
            "path {name:?} length {} raw {} vs {} at {bad:?}",
            name.len(),
            expected.len(),
            actual.len()
        );
    }
    if emit {
        println!(
            "{}",
            json!([
                "tar",
                name,
                encoded(bytes),
                exec,
                encoded(&expected[..expected.len() - 1024])
            ])
        );
    }
}
pub fn fixed() {
    compare(
        &format!("{}/{}/{}", "猫".repeat(24), "😀".repeat(25), "β".repeat(35)),
        b"x",
        false,
        true,
    );
    for name in [
        "bin/exact",
        "bin/exact.exe",
        "manifest.json",
        "lib/wasm32-unknown-unknown/libexact_plan.rlib",
        "dir/λ",
        "a/☃.txt",
        "a/.../foo",
        "b/c/d",
        "abc c",
        "d/.a",
    ] {
        for exec in [false, true] {
            compare(name, b"data", exec, true);
        }
    }
    for n in [0, 1, 7, 8, 511, 512, 513, 1023, 1024, 1025] {
        compare(
            "payload",
            &(0..n).map(|i| i as u8).collect::<Vec<_>>(),
            false,
            true,
        );
    }
    for n in [
        98, 99, 100, 101, 127, 154, 155, 156, 254, 255, 256, 257, 510, 511, 512, 513,
    ] {
        compare(&"x".repeat(n), &[], false, true);
        compare(&format!("{}/entry", "d".repeat(n)), b"x", true, true);
    }
    for (a, b) in [
        (5, 94),
        (4, 96),
        (9, 100),
        (9, 101),
        (154, 100),
        (155, 100),
        (155, 101),
        (156, 99),
        (156, 100),
        (156, 101),
        (98, 2),
        (99, 1),
        (100, 1),
        (101, 1),
    ] {
        compare(
            &format!("{}/{}", "a".repeat(a), "b".repeat(b)),
            b"z",
            true,
            true,
        );
    }
    for n in [96, 97, 98, 99, 100] {
        for s in ["λ", "😀", "/abc", "/.file", "/..file", "/λ/f"] {
            compare(
                &format!("{}{s}{}", "x".repeat(n), "z".repeat(178)),
                b"c",
                false,
                true,
            );
        }
    }
    for n in [2, 3, 4, 10, 25, 26, 30, 49, 50, 51, 52, 76, 80] {
        compare(&format!("{}tail", "some/".repeat(n)), b"q", false, true);
    }
}
pub fn random(next: &mut impl FnMut() -> u64) {
    let alphabet = [
        "α", "β", "c", "e", "a", "f", "b", "λ", "_", "x", "0", "-", "猫", "😀",
    ];
    let mut name = String::new();
    for i in 0..1 + next() % 4 {
        if i != 0 {
            name.push('/');
        }
        let sym = alphabet[next() as usize % alphabet.len()];
        name.push_str(&sym.repeat(1 + (next() % 70) as usize));
    }
    let mut buf = [0; 513];
    for b in &mut buf[..16] {
        *b = next() as u8;
    }
    compare(&name, &buf[..next() as usize % 514], next() % 2 == 0, false);
}

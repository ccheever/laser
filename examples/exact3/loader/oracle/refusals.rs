// Exercise public failures outside the observed upstream test cases.
use exact_loader::{
    exls::*,
    faults::{Action, Faults, Row},
};

fn main() {
    // The two flag methods have distinct wrappers over the same K body.
    // Compare both on all combinations including an unrelated high bit.
    for flags in [0, 1, 2, 3, 0x8000, 0xffff] {
        let manifest = ExlsManifest {
            flags,
            plan_sha256_prefix: [0; 8],
            pre_url_rows: vec![],
        };
        println!(
            "flags {flags} {} {}",
            manifest.has_route_guards(),
            manifest.has_route_dependent()
        );
    }
    for prefix in ["", "x"] {
        let row = Row {
            prefix: prefix.into(),
            method: None,
            after: 0,
            park: false,
            times: Some(0),
            action: Action::Pass,
        };
        println!("{}", Faults::new(vec![row]).err().unwrap());
    }
    let reject = |data: &[u8], check| println!("{}", decode(data, check, false).unwrap_err());
    let mut raw = vec![0; 65537];
    reject(&raw, None);
    reject(&raw[..16], None);
    raw.truncate(17);
    raw[16] = 9;
    raw[6] = 0xfa;
    reject(&raw, Some(b"abc"));
    raw[..4].copy_from_slice(b"EXLS");
    reject(&raw, Some(b"abc"));
    raw[4] = 1;
    reject(&raw, Some(b"abc"));
    raw[6] = 3;
    reject(&raw, Some(b"abc"));
    reject(&raw, None);
    raw[16] = 1;
    for tail in [
        &b""[..],
        b"\x01\0",
        b"\x01\0\xff",
        b"\0\0\0\0",
        b"\0\0\0\0\x11",
        b"\0\0\0\0\0",
        b"\0\0\0\0\0\x01\x80\0\0",
        b"\0\0\0\0\0\x01\0\0\0",
        b"\0\0\0\0\0\0\0\0\0x",
    ] {
        reject(&[raw.as_slice(), tail].concat(), None);
    }
    raw[16] = 0;
    raw.push(0);
    reject(&raw, None);
    let mut row = ExlsRow {
        method: "BAD".into(),
        url: "?".into(),
        headers: vec![(" ".into(), "\r".into()); 17],
        body: vec![0; 32769],
    };
    let refuse = |row: &ExlsRow, n| {
        println!(
            "{}",
            encode(&ExlsManifest {
                flags: 0,
                plan_sha256_prefix: [0; 8],
                pre_url_rows: vec![row.clone(); n]
            })
            .unwrap_err()
        )
    };
    refuse(&row, 9);
    refuse(&row, 1);
    row.method = "GET".into();
    refuse(&row, 1);
    row.url = "https://a".into();
    refuse(&row, 1);
    row.headers.truncate(1);
    refuse(&row, 1);
    row.headers[0].0 = "A\"\\\u{1}\n\u{301}\u{200d}🦀".into();
    refuse(&row, 1);
    row.headers[0].0 = "Host".into();
    refuse(&row, 1);
    row.headers[0].1.clear();
    refuse(&row, 1);
    row.headers.clear();
    row.url.push_str(&"x".repeat(65536));
    refuse(&row, 1);
    row.body.truncate(32768);
    refuse(&row, 1);
    row.url.truncate(9);
    refuse(&row, 2);
}

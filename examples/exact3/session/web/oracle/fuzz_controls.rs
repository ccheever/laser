// Exercise every control variant with arbitrary strings, including every
// control byte, supplementary characters and replacement of invalid UTF-8.
fn controls(i: u32, seed: u64, bytes: &[u8], before: &str, after: &str) {
    use serde_json::json;
    let mut buf = [0; 512];
    let name = format!(
        "{}{}{}",
        String::from_utf8_lossy(bytes),
        char::from(bytes[0]),
        before
    );
    let flag = bytes[1] & 1 != 0;
    let url = (bytes[3] & 1 != 0).then_some(after);
    let kind = 1 + i % 7;
    let id = seed % 9007199254740992;
    let value = match kind {
        1 if flag => json!({"position":"selection"}),
        1 => json!({"position":true}),
        2 => json!({"edit_decision":{"id":id,"accept":flag}}),
        3 => json!({"begin_replay":name,"source_revision":before}),
        4 => json!({"finish_replay":flag}),
        5 => json!({"recover_edit":name}),
        6 => json!({"error":name}),
        _ => {
            let mut msg = json!({"baseline":flag,"slot":name});
            if flag {
                msg["source_revision"] = before.into();
            }
            if let Some(u) = url {
                msg["url"] = u.into();
            }
            json!({"reload_edit":msg})
        }
    };
    let n = k::sw_command(
        kind,
        flag,
        id,
        name.as_bytes(),
        before.as_bytes(),
        after.as_bytes(),
        url.is_some(),
        &mut buf,
    )
    .unwrap();
    let mut expected = serde_json::to_vec(&value).unwrap();
    expected.push(b'\n');
    assert_eq!(n, expected.len() as i64, "command {i} {value}");
    assert_eq!(buf[..n as usize], expected, "command {i} {value}");
    let n = k::sw_reopen(name.as_bytes(), before.as_bytes(), &mut buf).unwrap();
    let expected = serde_json::to_vec(&json!({"reopen":name,"revision":before})).unwrap();
    assert_eq!(&buf[..n as usize], expected, "reopen {i} {name:?}");
    let n = k::sw_resource(seed, &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], format!("port:{seed}").as_bytes());
    let mut revision = [0; 16];
    assert!(k::sw_revision(before.as_bytes(), after.as_bytes(), &mut revision).unwrap());
    assert_eq!(
        &revision,
        exact_session_host::revision_of(before.as_bytes(), after.as_bytes()).as_bytes()
    );
    let found = match i % 3 {
        0 => before,
        1 => after,
        _ => &name,
    };
    let which = if found == before {
        1
    } else if found == after {
        2
    } else {
        0
    };
    assert_eq!(
        k::sw_source(found.as_bytes(), before.as_bytes(), after.as_bytes()).unwrap(),
        which
    );
    assert_eq!(
        k::sw_listener(found.as_bytes(), before.as_bytes(), after.as_bytes()).unwrap(),
        (which + 2) % 3
    );
}

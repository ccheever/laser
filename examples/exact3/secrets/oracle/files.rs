use super::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn start(case: &str) {
    println!("pub fn test_sec_{case}() -> bool:\n\tfacets no_gc, fuel");
}

fn check(expr: impl std::fmt::Display) {
    println!("\tif not ({expr}): return false");
}

fn sequence(fun: &str, args: &str, steps: &[u32]) {
    let mut previous = 0;
    for step in steps {
        check(format!("sec_{fun}(step: {previous},{args})=={step}"));
        previous = *step;
    }
}

pub fn emit() {
    let temp = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let dir = temp.path().join("secrets");
    let backend = LoggedFileBackend::new(&dir, Default::default());
    start("ordinary");
    let entry = backend.journal().lock().unwrap()[0].replace(dir.to_str().unwrap(), "root");
    println!("\tvar dst: FixedArray[u8,128]=fixed_new()");
    check(format!(
        "sec_log(path: b\"root\",edit dst: dst.as_mut_slice())=={}",
        entry.len()
    ));
    check(format!(
        "gr_eq(a: dst.as_slice().take({}),b: {})",
        entry.len(),
        bytes(entry)
    ));
    for value in [None, Some("v1"), Some("v2"), None, None] {
        let exists = dir.exists();
        let missing = !dir.join("api.token").exists() && value.is_none();
        backend.write_typed("api.token", value).unwrap();
        assert_eq!(backend.read_typed("api.token").unwrap().as_deref(), value);
        let steps: &[u32] = match (exists, missing) {
            (false, true) => &[1, 12],
            (false, false) => &[2, 3, 4, 5, 6, 7, 8, 9, 11, 12],
            (true, false) => &[3, 7, 8, 9, 11, 12],
            (true, true) => &[3, 7, 10, 11, 12],
        };
        sequence(
            "store",
            &format!(
                "exists: {exists},present: {},parent: true,missing: {missing}",
                value.is_some()
            ),
            steps,
        );
    }
    println!("\treturn true");
    let store = backend.file_oauth_store().unwrap();
    let lease = store.lease().unwrap();
    let oauth = dir.join(".oauth~");
    start("publication");
    for (value, allowed) in [
        (Some("previous"), true),
        (Some("expired"), false),
        (Some("retry"), true),
        (None, false),
        (None, true),
    ] {
        let before = lease.read_credential("session").unwrap();
        let mut calls = 0;
        let installed = lease
            .write_credential_if("session", value, &mut || {
                calls += 1;
                assert_eq!(
                    fs::read_to_string(oauth.join(".staging~")).ok().as_deref(),
                    value
                );
                assert_eq!(lease.read_credential("session").unwrap(), before);
                allowed
            })
            .unwrap();
        assert_eq!(calls, 1);
        let present = value.is_some();
        assert!(!oauth.join(".staging~").exists());
        let published = lease.read_credential("session").unwrap();
        assert_eq!(
            published.as_deref(),
            if installed { value } else { before.as_deref() }
        );
        let mut steps = if present { vec![1, 2, 3, 4] } else { vec![4] };
        let mut permits = vec![1, 2];
        if installed {
            permits.extend([3, 4]);
            if present {
                permits.push(5);
            }
            permits.push(6);
            steps.extend([if present { 5 } else { 6 }, 7, 13]);
        } else {
            permits.push(7);
            if present {
                steps.extend([8, 10]);
            }
            steps.push(12);
        }
        sequence(
            "permit",
            &format!("allowed: {allowed},staged: {present}"),
            &permits,
        );
        let mut prev = 0;
        for next in steps {
            let completion = if prev == 4 && !allowed { 2 } else { 0 };
            check(format!(
                "sec_stage(step: {prev},completion: {completion},present: {present})=={next}"
            ));
            prev = next;
        }
    }
    println!("\treturn true");
    start("lease");
    // Use the installed marker to recover the four numeric fields. The
    // path and host inode numbers stay out of the reproducible vectors.
    let recorded = fs::read(oauth.join(".lease~")).unwrap();
    let end = recorded.iter().position(|&b| b == b'\n').unwrap();
    let numbers: Vec<u64> = std::str::from_utf8(&recorded[..end])
        .unwrap()
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(numbers.len(), 5);
    assert_eq!(numbers[0], 2);
    assert_eq!(
        &recorded[end + 1..],
        dir.canonicalize().unwrap().as_os_str().as_encoded_bytes()
    );
    for (exists, pinned) in [(false, false), (true, true), (true, false)] {
        let steps: Vec<_> = (1..=24)
            .filter(|i| !(exists && (*i == 3 || *i == 7) || pinned && *i == 23))
            .collect();
        sequence(
            "lease",
            &format!("exists: {exists},pinned: {pinned},same: true"),
            &steps,
        );
    }
    println!("\treturn true");
    start("binding");
    let marker = oauth.join(".lease~");
    let inode = |p: &Path| std::os::unix::fs::MetadataExt::ino(&p.metadata().unwrap());
    let held = fs::File::open(&marker).unwrap();
    let original = inode(&marker);
    drop(lease);
    store.lease().unwrap();
    assert_eq!(original, inode(&marker));
    sequence(
        "attachment",
        "known: true,matched: true,unix: true",
        &[1, 2, 9],
    );
    let moved = temp.path().join("moved");
    fs::rename(&dir, &moved).unwrap();
    let new = LoggedFileBackend::new(&moved, Default::default())
        .file_oauth_store()
        .unwrap();
    new.lease().unwrap();
    assert_ne!(original, inode(&moved.join(".oauth~/.lease~")));
    drop(held);
    sequence(
        "attachment",
        "known: true,matched: false,unix: true",
        &[1, 2, 3, 4, 5, 6, 7, 8, 10],
    );
    sequence(
        "attachment",
        "known: false,matched: false,unix: true",
        &[1, 3, 4, 5, 6, 8, 10],
    );
    println!("\treturn true");
    start("flights");
    for (old, next) in [
        ("1", "2"),
        ("2", "1"),
        ("9223372036854775808", "18446744073709551615"),
        ("4", "18446744073709551616"),
        ("3", "03"),
        ("x", "9"),
    ] {
        let prefix = "auth.flight.0123456789abcdef.r";
        let key = format!("{prefix}{old}");
        let name = format!("{prefix}{next}");
        drop(new.try_flight(&key).unwrap());
        drop(new.try_flight(&name).unwrap());
        let entry = format!(".flight-{key}~");
        check(format!(
            "sec_prune(name: {},entry: {})=={}",
            bytes(name),
            bytes(&entry),
            !moved.join(entry).exists()
        ));
    }
    println!("\treturn true");
    start("leaf");
    for (mode, link) in [
        (0o600, false),
        (0o644, false),
        (0o600, true),
        (0o400, false),
    ] {
        let entry = moved.join(".flight-checked~");
        fs::write(&entry, b"").unwrap();
        fs::set_permissions(&entry, fs::Permissions::from_mode(mode)).unwrap();
        let extra = moved.join("other-link");
        if link {
            fs::hard_link(&entry, &extra).unwrap();
        }
        let code = match new.try_flight("checked") {
            Ok(_) => 0,
            Err(SecretError::Io(m)) if m.contains("single link") => 1,
            Err(SecretError::Io(m)) if m.contains("0600") => 2,
            Err(SecretError::Io(m)) if mode == 0o400 && m.contains("Permission denied") => {
                fs::remove_file(entry).unwrap();
                continue;
            }
            _ => panic!(),
        };
        check(format!(
            "sec_leaf(links: {},mode: {mode})=={code}",
            if link { 2 } else { 1 }
        ));
        if link {
            fs::remove_file(extra).unwrap();
        }
        fs::remove_file(entry).unwrap();
    }
    println!("\treturn true");
    start("exposure");
    for mode in [0o700, 0o770, 0o1700, 0o1300, 0o705] {
        let parent = temp.path().join(format!("mode{mode}"));
        let s = LoggedFileBackend::new(&parent, Default::default())
            .file_oauth_store()
            .unwrap();
        s.lease()
            .unwrap()
            .write_credential("session", Some("previous"))
            .unwrap();
        let path = parent.join(".oauth~");
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let exposed = s.lease().is_err();
        check(format!("sec_exposed(mode: {mode})=={exposed}"));
        if exposed {
            let restored = path.metadata().unwrap().permissions().mode() & 0o7777;
            check(format!(
                "sec_protect(original: {mode},done: true,populated: true)=={restored}"
            ));
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    println!("\treturn true");
}

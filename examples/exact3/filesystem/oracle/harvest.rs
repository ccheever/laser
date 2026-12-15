// Compiled as the test module of a scratch copy of the stock binary.
// Local names instrument calls from the unchanged, included test bodies.
include!(concat!(env!("RUST_TREE"), "/filesystem/src/tests.rs"));

fn snapshot(root: &std::path::Path) -> Value {
    fn walk(base: &Path, dir: &Path, map: &mut serde_json::Map<String, Value>) {
        for entry in fs::read_dir(dir).unwrap() {
            let item = entry.unwrap();
            let path = item.path();
            let key = path
                .strip_prefix(base)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            let t = item.file_type().unwrap();
            let v = if t.is_dir() {
                walk(base, &path, map);
                json!("dir")
            } else if t.is_file() {
                json!({"file":STANDARD.encode(fs::read(&path).unwrap())})
            } else if t.is_symlink() {
                json!("link")
            } else {
                json!("fifo")
            };
            map.insert(key, v);
        }
    }
    let mut map = serde_json::Map::new();
    walk(root, root, &mut map);
    Value::Object(map)
}

fn record(value: Value) {
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("VECTOR_FILE").unwrap())
        .unwrap();
    writeln!(f, "{value}").unwrap();
}

fn answer(r: &io::Result<Value>) -> Value {
    match r {
        Ok(v) => json!({"value":v}),
        Err(e) => json!({"error":e.to_string(), "errno":e.raw_os_error()}),
    }
}

fn operate(root: &Directory, input: &Value, locked: Option<&Lock>) -> io::Result<Value> {
    use std::os::fd::AsRawFd;
    let thread = std::thread::current();
    let case = thread.name().unwrap();
    if case.contains("concurrent_intermediate") {
        // The atomic exchange remains live in integration. Snapshotting
        // a racing directory would itself be a racy reference operation.
        let result = super::operate(root, input, locked);
        record(json!({"case":case,"race":true,"request":input,"answer":answer(&result)}));
        return result;
    }
    #[cfg(target_os = "macos")]
    let path = {
        let mut name = [0i8; libc::PATH_MAX as usize];
        // SAFETY: F_GETPATH writes up to PATH_MAX bytes, including NUL.
        unsafe {
            assert_eq!(
                libc::fcntl(root.0.as_raw_fd(), libc::F_GETPATH, name.as_mut_ptr()),
                0
            );
            std::path::PathBuf::from(std::ffi::CStr::from_ptr(name.as_ptr()).to_str().unwrap())
        }
    };
    #[cfg(target_os = "linux")]
    let path = fs::read_link(format!("/proc/self/fd/{}", root.0.as_raw_fd())).unwrap();
    let before = snapshot(&path);
    let busy = File::open(path.join(".retained/.lock")).is_ok_and(|f| f.try_lock().is_err());
    let result = super::operate(root, input, locked);
    let mut request = input.clone();
    let mut copied = Value::Null;
    if input["op"] == "copy" {
        let target = Path::new(input["target"].as_str().unwrap());
        request["target"] = json!(target.strip_prefix(&path).ok().and_then(Path::to_str));
        copied = snapshot(target);
    }
    record(
        json!({"case":case,"request":request,"answer":answer(&result),
                 "before":before,"after":snapshot(&path),"busy":busy,"copy":copied,
                 "lock":locked.map(|l| json!({"op":"lock","path":l.path,
                    "token":std::str::from_utf8(&l.token).unwrap()}))}),
    );
    result
}

fn read_request(input: &Value) -> io::Result<Value> {
    let path = Path::new(input["root"].as_str().unwrap());
    let result = super::read_request(input);
    record(
        json!({"case":"resident_reader_reopens_roots_and_refuses_mutations",
        "request":input,"answer":answer(&result),"reads":true,
        "before":snapshot(path),"after":snapshot(path)}),
    );
    result
}

#[test]
fn vector_boundaries_and_seeded() {
    let fixture = Fixture::new();
    let root = fixture.dir("vectors");
    let mut seed = 0x1030002u32;
    for (i, len) in [
        0, 1, 2, 3, 7, 9, 55, 56, 63, 64, 65, 127, 128, 255, 513, 65537,
    ]
    .into_iter()
    .enumerate()
    {
        let data: Vec<u8> = (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let name = format!("é-{i}");
        let req = json!({"op":"put","path":name,"token":TOKEN,"immutable":true,"bytes":STANDARD.encode(&data)});
        operate(&root, &req, None).unwrap();
        operate(&root, &req, None).unwrap();
        operate(&root, &json!({"op":"get","path":name}), None).unwrap();
        operate(&root, &json!({"op":"inventory"}), None).unwrap();
        root.unlink(&name).unwrap();
    }
    for body in [
        "YQ", "YQ=", "YR==", "YQ=A", "___=", "", "AA==", "AB==", "A===",
    ] {
        let _ = operate(
            &root,
            &json!({"op":"put","bytes":body,"path":"x","token":TOKEN}),
            None,
        );
    }
    for path in ["", "a//b", "a\\b", "a/..", "/a", "a/b/", "a\0b", "x"] {
        let _ = operate(
            &root,
            &json!({"op":"put","bytes":"WA==","immutable":true,"path":path,"token":TOKEN}),
            None,
        );
    }
    for req in [
        json!({"op":"list","path":"."}),
        json!({"op":"put","path":"x","bytes":"","token":"bad"}),
        json!({"op":"put","path":"x"}),
        json!({"op":"put","path":"x","bytes":""}),
        json!({"op":"tree","paths":[7]}),
        json!({"op":"tree","limit":0}),
        json!({}),
        json!({"op":"invalid","path":"x"}),
        json!({"op":"head","path":"x","bytes":"","token":TOKEN}),
    ] {
        let _ = operate(&root, &req, None);
    }
}

#[test]
fn vector_release_single_and_session() {
    let fixture = Fixture::new();
    let root = fixture.dir("one");
    let digest = format!("{:x}", Sha256::digest("payload"));
    let req = json!({"op":"retain","token":TOKEN,"path":format!("{}/1","f".repeat(32)),
        "quota":4096,"blobs":{digest.as_str():STANDARD.encode("payload")},
        "files":{"exact.json":"","assets.json":STANDARD.encode(json!({"assets":[{"sha256":digest}]}).to_string())}});
    operate(&root, &req, None).unwrap();
    operate(
        &root,
        &json!({"op":"release","blobs":[digest],"token":TOKEN}),
        None,
    )
    .unwrap();
    let held = Lock::acquire(&root, ".exact/prod/cohort/.lock", TOKEN).unwrap();
    let mut head = json!({"op":"head","path":held.head,"token":TOKEN,"previousDigest":null,"bytes":STANDARD.encode("head")});
    let mut stale = head.clone();
    stale["previousDigest"] = json!("unavailable");
    assert!(operate(&root, &stale, Some(&held)).is_err());
    operate(&root, &head, Some(&held)).unwrap();
    head["previousDigest"] = json!(format!("{:x}", Sha256::digest("head")));
    operate(&root, &head, Some(&held)).unwrap();
    let _ = operate(
        &root,
        &json!({"op":"release","token":TOKEN,"blobs":["?"]}),
        None,
    );
    let _ = operate(
        &root,
        &json!({"op":"retain","token":TOKEN,"path":format!("{}/2","a".repeat(32)),
        "quota":4096,"files":{"exact.json":"","assets.json":"e30="}}),
        None,
    );
}

// Reissue the distinct race inputs on stable sides of the exchange.
// The integrated suite still runs the original racing loop separately.
#[test]
fn vector_stable_sides() {
    let f = Fixture::new();
    let root = f.dir("origin");
    let legitimate = f.dir("origin/.exact");
    legitimate.write("value", b"public", false, TOKEN).unwrap();
    let outside = f.dir("outside");
    outside.write("value", b"secret", false, TOKEN).unwrap();
    outside.child("private-only", true).unwrap();
    symlink(f.path("outside"), f.path("swap")).unwrap();
    for _ in 0..2 {
        let _ = operate(&root, &json!({"op":"get","path":".exact/value"}), None);
        let _ = operate(&root, &json!({"op":"list","path":".exact"}), None);
        let _ = operate(
            &root,
            &json!({"op":"put","path":".exact/new/leaf","bytes":STANDARD.encode("safe"),"token":TOKEN}),
            None,
        );
        if let Ok(source) = Directory::root(f.path("origin/.exact").to_str().unwrap(), false) {
            operate(&source, &json!({"op":"tree"}), None).unwrap();
        }
        if let Ok(lock) = Lock::acquire(&root, ".exact/prod/cohort/.lock", TOKEN) {
            operate(&root,&json!({"op":"head","path":lock.head,"bytes":STANDARD.encode("head"),"previousDigest":null,"token":TOKEN}),Some(&lock)).unwrap();
        }
        exchange(&f.path("origin/.exact"), &f.path("swap"));
    }
}

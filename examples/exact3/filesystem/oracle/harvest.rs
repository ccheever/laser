// Compiled as the test module of a scratch copy of the stock binary.
// Local names instrument calls from the unchanged, included test bodies.
include!(concat!(env!("LANE_ROOT"), "/rust/filesystem/src/tests.rs"));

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

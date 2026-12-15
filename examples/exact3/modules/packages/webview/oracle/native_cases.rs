use super::*;
use exact_module_door::{
    lease::{Admission, HostCoordinatorRegistry},
    Binding, CallOrigin, DoorError, ModuleDoor, PermissionState,
};
use native::{DoorCallOutcome, NativeWebViewHost, NavigationPolicy};
use std::path::Path;

pub fn run() {
    navigation();
    let root = std::env::temp_dir().join(format!("wv-native-{}", std::process::id()));
    let mut g = SessionGrants::default();
    g.allow_capability(GRANT_ATTACH);
    g.allow_capability(GRANT_ADMIN);
    for (destroy, foreign) in [(false, false), (true, false), (false, true), (true, true)] {
        queue(&root, &g, destroy, foreign);
    }
    host(&root, &g);
    std::fs::remove_dir_all(root).unwrap();
}
fn navigation() {
    for (origins, urls) in [
        (
            vec!["https://checkout.example", "https://sso.example"],
            vec![
                "https://checkout.example/start",
                "https://checkout.example/confirm",
                "https://evil.example/phish",
                "https://checkout.example/done",
                "https://sso.example/login",
            ],
        ),
        (
            vec!["https://checkout.example"],
            vec![
                "https://checkout.example/cart",
                "https://attacker.example/steal",
            ],
        ),
        (
            vec!["https://a.example", "https://b.example"],
            vec!["https://a.example/start", "https://b.example/next"],
        ),
        (
            vec!["HTTPS://A", "http://a", "https://a"],
            vec![
                "",
                " \n",
                "a",
                "http://a",
                "FTP://a",
                "HTTPS://A?ok",
                "https://A#x",
                "https://a/a@b",
                "https://a\\",
                "https://u@a",
                "\u{2003}https://A\u{a0}",
                "https://a/ x",
                "https://a/\x7f",
                "https://a/b\nc",
                "https://",
                "https:///",
                "https://a:443",
                &format!("https://a/{}", "a".repeat(4086)),
                &format!("https://a/{}", "a".repeat(4087)),
            ],
        ),
    ] {
        let mut policy = NavigationPolicy::origins(origins);
        let rows = packed(
            &policy
                .allowed_origins
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        );
        for https in [true, false] {
            policy.allow_https_only = https;
            for raw in &urls {
                let (n, s) = match policy.validate_url(raw) {
                    Ok(v) => (v.len() as i64, v),
                    Err(WebViewError::NavigationBlocked(s)) => (-1 - s.len() as i64, s),
                    _ => panic!(),
                };
                check(format!("var dst: FixedArray[u8, 256]=fixed_new()\n\tlet n=wv_navigate(https: {https}, origins: {rows}, raw: {}, edit dst: dst.as_mut_slice())\n\treturn n=={n} and dst.as_slice().eq_at(0,{})",lit(raw),lit(&s)));
            }
        }
    }
}
fn door(g: &SessionGrants, sid: u64) -> ModuleDoor {
    let mut d = ModuleDoor::new(sid, 1, Target::Ios, vec![schema()], g.clone(), false).unwrap();
    d.bind_package(
        PACKAGE_ID,
        "default",
        Binding::Real,
        BTreeSet::from(["embed".into(), "partitioned".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    d
}
fn args(key: &str) -> BTreeMap<String, serde_json::Value> {
    BTreeMap::from([("partitionId".into(), json!(key))])
}
fn admit(d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry, key: &str) -> u64 {
    let (ctx, a) = d
        .admit_call(
            c,
            PACKAGE_ID,
            "deletePartition",
            &args(key),
            10,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        )
        .unwrap();
    assert!(matches!(a, Admission::Acquired(_)));
    ctx.request_id
}
fn push(
    h: &mut NativeWebViewHost,
    d: &mut ModuleDoor,
    c: &mut HostCoordinatorRegistry,
    g: &SessionGrants,
    key: &str,
    owner: u64,
) -> u64 {
    match h
        .call_through_door(
            d,
            c,
            g,
            "deletePartition",
            args(key),
            owner,
            CallOrigin::App,
        )
        .unwrap()
    {
        DoorCallOutcome::Queued { request_id, .. } => request_id,
        _ => panic!(),
    }
}
fn record(id: u64, item: &[u8]) -> Vec<u8> {
    let mut row = id.to_le_bytes().to_vec();
    row.extend(u32::try_from(item.len()).unwrap().to_le_bytes());
    row.extend(item);
    row
}
fn fields(data: &[&str]) -> Vec<u8> {
    let mut bytes = vec![];
    for s in data {
        bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        bytes.extend(s.as_bytes())
    }
    bytes
}
fn queue(root: &Path, g: &SessionGrants, destroy: bool, foreign: bool) {
    let mut d = door(g, 4);
    let mut c = HostCoordinatorRegistry::default();
    let mut a = NativeWebViewHost::new("app.shop", 4, 1, Target::Ios, root);
    let mut b = NativeWebViewHost::new("app.shop", 5, 1, Target::Ios, root);
    let (hold, key, next) = match (destroy, foreign) {
        (false, false) => ("holder", "cancelled", "successor"),
        (true, false) => ("holder-2", "destroyed", "after-destroy"),
        (false, true) => ("holder-3", "cancelled-3", "successor-3"),
        (true, true) => ("holder-4", "destroyed-4", "successor-4"),
    };
    let holder = admit(&mut d, &mut c, hold);
    let id = push(&mut a, &mut d, &mut c, g, key, 11);
    let successor = if !destroy || foreign {
        push(
            if foreign { &mut b } else { &mut a },
            &mut d,
            &mut c,
            g,
            next,
            11,
        )
    } else {
        0
    };
    let woken = d.deliver_reply(&mut c, holder, &Ok(json!(null))).unwrap();
    assert_eq!(woken[0].0, id);
    let more = if destroy {
        a.destroy_through_door(&mut d, &mut c)
    } else {
        a.cancel_queued(&mut d, &mut c, g, id).unwrap()
    };
    let mut resumed = a.take_resumed();
    let foreign_count = more.len();
    if foreign {
        assert_eq!(more[0].0, successor);
        assert!(a.drain_woken(&mut d, &mut c, g, woken.clone()).is_empty());
        assert!(b.drain_woken(&mut d, &mut c, g, more.clone()).is_empty());
        resumed = b.take_resumed();
    }
    let args = fields(&["deletePartition", "partitionId", key]);
    let first = record(id, &args);
    let mut rows = first.clone();
    let mut after = vec![];
    if successor != 0 && !foreign {
        after = record(
            successor,
            &fields(&["deletePartition", "partitionId", next]),
        );
        rows.extend(&after);
    }
    let wake = record(id, &woken[0].1 .0.to_le_bytes());
    let mut test = format!(
        "var dst: FixedArray[u8, 256]=fixed_new()
	let r=wv_queue(rows: b\"\", op: 0, id: {id}, item: {}, edit dst: dst.as_mut_slice())
	if r!={} or not dst.as_slice().eq_at(0,{}): return false
	if wv_wake(mode: 0, queued: {}, pending: {})!=4: return false
	let n=wv_queue(rows: {}, op: {}, id: {id}, item: b\"\", edit dst: dst.as_mut_slice())
	if n!={} or not dst.as_slice().eq_at(0,{}): return false\n\t",
        bytes(&args),
        first.len(),
        bytes(&first),
        bytes(&rows),
        bytes(&wake),
        bytes(&rows),
        if destroy { 3 } else { 2 },
        (1u64 << 32) + after.len() as u64,
        bytes(&after)
    );
    if destroy {
        test+=&format!("if wv_wake(mode: 1, queued: {}, pending: b\"\")!=1 or wv_wake(mode: 1, queued: b\"\", pending: b\"\")!=2: return false\n\t",bytes(&first));
    }
    if foreign {
        let transfer = record(more[0].0, &more[0].1 .0.to_le_bytes());
        test += &format!(
            "if wv_wake(mode: {}, queued: b\"\", pending: {})!=3: return false\n\t",
            if destroy { 2 } else { 0 },
            bytes(&transfer)
        );
    }
    if successor != 0 {
        assert_eq!(resumed.len(), 1);
        let (rid, result) = &resumed[0];
        let v = serde_json::to_vec(&result).unwrap();
        let done = record(*rid, &v);
        test+=&format!("let done=wv_queue(rows: b\"\", op: 1, id: {successor}, item: {}, edit dst: dst.as_mut_slice())\n\tif done!={} or not dst.as_slice().eq_at(0,{}): return false\n\t",bytes(&v),done.len(),bytes(&done));
    } else {
        assert!(resumed.is_empty())
    }
    test+=&format!("return wv_door(state: b\"\", event: 3, flag: {foreign}, operation: b\"\")=={} and wv_wake(mode: 0, queued: b\"\", pending: b\"\")==0",foreign_count*9);
    check(test);
}
fn host(root: &Path, g: &SessionGrants) {
    let mut h = NativeWebViewHost::new("app.shop", 2, 1, Target::Ios, root);
    let mut d = door(g, 2);
    let mut c = HostCoordinatorRegistry::default();
    let view = h
        .mount_persistent(
            g,
            "checkout-auth",
            "https://checkout.example/start",
            NavigationPolicy::origins(["https://checkout.example", "https://sso.example"]),
        )
        .unwrap();
    let url = "https://checkout.example/confirm";
    let origin = h.navigate(view, url).unwrap();
    assert!(h.navigate(view, "https://evil.example/phish").is_err());
    let now = h.current_url(view).unwrap();
    let wire = fields(&["https://checkout.example", "https://sso.example"]);
    check(format!("var a: FixedArray[u8, 384]=fixed_new()
	var b: FixedArray[u8, 384]=fixed_new()
	let n=wv_init(sid: 2, generation: 1, web: false, app: b\"app.shop\", edit dst: a.as_mut_slice())
	if wv_info(state: a.as_slice(), field: 0)!={} or wv_info(state: a.as_slice(), field: 1)!={}: return false
	let r=wv_mount(state: a.as_slice().take(n), ephemeral: false, key: b\"checkout-auth\", origin: b\"https://checkout.example\", policy: {}, url: b\"https://checkout.example/start\", edit dst: b.as_mut_slice())
	let z=wv_update(state: b.as_slice().take(as_u32(r)), sid: 2, generation: 1, id: 1, op: 1, value: 0, origin: {}, data: {}, payload: b\"\", edit dst: a.as_mut_slice())
	return z>0 and a.as_slice().eq_at(as_u32(z)-{},{})",h.session_id(),h.generation(),bytes(&wire),lit(&origin),lit(url),now.len(),lit(now)));
    for (op, params) in [
        ("listPartitions", BTreeMap::new()),
        ("deletePartition", args("checkout-auth")),
    ] {
        let result = h
            .call_through_door(&mut d, &mut c, g, op, params, 1, CallOrigin::App)
            .unwrap();
        let tag = match result {
            DoorCallOutcome::Settled(v, w) if w.is_empty() => {
                if v.is_null() {
                    7
                } else {
                    assert_eq!(v, json!([{"partitionId":"checkout-auth"}]));
                    6
                }
            }
            _ => panic!(),
        };
        check(format!("var s: FixedArray[u8, 64]=fixed_new()
	let n=wv_init(sid: 2, generation: 1, web: false, app: b\"app.shop\", edit dst: s.as_mut_slice())
	return n>0 and wv_door(state: s.as_slice(), event: 0, flag: false, operation: {})==2 and wv_door(state: s.as_slice(), event: 1, flag: false, operation: {})==4 and wv_door(state: s.as_slice(), event: 2, flag: false, operation: {})=={tag}",lit(op),lit(op),lit(op)));
    }
    let held = admit(&mut d, &mut c, "other");
    let queued = push(&mut h, &mut d, &mut c, g, "keep-me", 11);
    let cancelled = push(&mut h, &mut d, &mut c, g, "keep-me", 12);
    let data = fields(&["deletePartition", "partitionId", "keep-me"]);
    let left = record(queued, &data);
    let both = [&left[..], &record(cancelled, &data)].concat();
    let first = h.cancel_queued(&mut d, &mut c, g, cancelled).is_some();
    let second = h.cancel_queued(&mut d, &mut c, g, cancelled).is_some();
    h.settle_through_door(&mut d, &mut c, g, held, &Ok(json!(null)))
        .unwrap();
    assert_eq!(h.take_resumed(), [(queued, Ok(json!(null)))]);
    assert!(h.take_resumed().is_empty());
    check(format!("var dst: FixedArray[u8, 256]=fixed_new()
	let n=wv_queue(rows: {}, op: 2, id: {cancelled}, item: b\"\", edit dst: dst.as_mut_slice())
	if n!={} or not dst.as_slice().eq_at(0,{}): return false
	if wv_door(state: b\"\", event: 1, flag: true, operation: b\"deletePartition\")!=3: return false
	if wv_door(state: b\"\", event: 4, flag: {first}, operation: b\"\")!=10: return false
	if wv_door(state: b\"\", event: 4, flag: {second}, operation: b\"\")!=0: return false
	return wv_door(state: b\"\", event: 5, flag: true, operation: b\"\")==11 and wv_partition({})==15",bytes(&both),(((left.len()+1) as u64)<<32)+left.len() as u64,bytes(&left),packed(&["partitionId","keep-me"])));
    h.destroy();
    assert_eq!(
        h.call_through_door(
            &mut d,
            &mut c,
            g,
            "listPartitions",
            BTreeMap::new(),
            1,
            CallOrigin::App
        ),
        Err(DoorError::SessionDestroyed { session_id: 2 })
    );
    check(format!("var s: FixedArray[u8, 64]=fixed_new()
	let n=wv_init(sid: 2, generation: 1, web: false, app: b\"app.shop\", edit dst: s.as_mut_slice())
	let end=wv_destroy(edit state: s.as_mut_slice())
	return n==end and wv_info(state: s.as_slice(), field: 2)=={} and wv_door(state: s.as_slice(), event: 0, flag: false, operation: b\"listPartitions\")==1",h.is_destroyed() as u32));
}

pub fn diagnostic() {
    let mut grants = SessionGrants::default();
    grants.allow_capability(GRANT_ATTACH);
    grants.allow_capability(GRANT_ADMIN);
    let mut d = door(&grants, 51);
    let mut coords = HostCoordinatorRegistry::default();
    let mut h = NativeWebViewHost::new("app.shop", 51, 1, Target::Ios, std::env::temp_dir());
    // The door admits this call, but the execution grants are empty.
    let result = h.call_through_door(
        &mut d,
        &mut coords,
        &SessionGrants::default(),
        "listPartitions",
        BTreeMap::new(),
        1,
        CallOrigin::App,
    );
    let Err(DoorError::Custom { code, message }) = result else {
        panic!("{result:?}")
    };
    assert_eq!(code, GRANT_ADMIN);
    eq_buf(
        format!(
            "wv_admin_error(code: 1, detail: {}, edit dst: dst.as_mut_slice())",
            lit(GRANT_ADMIN)
        ),
        &message,
    );
}

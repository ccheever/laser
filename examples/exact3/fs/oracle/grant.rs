use super::bytes;
use exact_fs::{admit, FsError};
use exact_grants::{Grant, GrantSet, HttpMethod, Operation, Origin};
pub fn cases() {
    let origin = Origin::new("https", "example.org", 443);
    let reqs = [
        Operation::Fetch {
            origin: origin.clone(),
        },
        Operation::WebSocket {
            origin: origin.clone(),
        },
        Operation::FsRead {
            path: "app:/data".into(),
        },
        Operation::FsWrite {
            path: "app:/data".into(),
        },
        Operation::EnvRead {
            name: "HOME".into(),
        },
        Operation::SqliteOpen {
            path: "app:/data".into(),
        },
        Operation::SecretKeep {
            name: "example".into(),
        },
        Operation::StorageKv {
            scope: "example".into(),
        },
        Operation::NativeModule {
            module: "example".into(),
            op: "hi".into(),
        },
        Operation::FetchMethod {
            origin: origin.clone(),
            method: HttpMethod::Get,
        },
    ];
    for (i, op) in reqs.iter().enumerate() {
        let family = if i == 9 { 1 } else { i + 1 };
        let e = admit(&GrantSet::none(), op).unwrap_err();
        assert_eq!(e.message(), None);
        println!("pub fn test_efs_denied_{i}() -> bool:
\tfacets no_gc, fuel
\tif efs_permission_result(family: {family},allowed: false)!={family}: return false
\tvar buf: FixedArray[u8,80]=fixed_new()
\tlet n=efs_message(denied: true,display: true,family: {family},detail: b\"\",edit dst: buf.as_mut_slice())
\treturn n=={} and gr_eq(a: buf.as_slice().take(n),b: {})",e.to_string().len(),bytes(e.to_string().as_bytes()));
    }
    for (i, (grant, family, kind, name, mask, idx)) in [
        (Grant::Fetch(origin.clone()), 1, 1, "example.org", 128, 0),
        (Grant::Fetch(origin.clone()), 1, 1, "example.org", 128, 9),
        (
            Grant::WebSocket(origin.clone()),
            2,
            1,
            "example.org",
            128,
            0,
        ),
        (
            Grant::FetchMethods {
                target: exact_grants::FetchTarget::Origin(origin.clone()),
                methods: [HttpMethod::Get].into(),
            },
            1,
            1,
            "example.org",
            1,
            0,
        ),
        (
            Grant::FetchMethods {
                target: exact_grants::FetchTarget::Origin(origin.clone()),
                methods: [HttpMethod::Get].into(),
            },
            1,
            1,
            "example.org",
            1,
            9,
        ),
        (
            Grant::NativeModule {
                module: "example".into(),
                ops: Some(["hi".into()].into()),
            },
            9,
            0,
            "examplehi",
            0,
            8,
        ),
        (
            Grant::NativeModule {
                module: "example".into(),
                ops: Some(["ho".into()].into()),
            },
            9,
            0,
            "exampleho",
            0,
            8,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let ok = admit(&GrantSet::none().with(grant), &reqs[idx]).is_ok();
        let host = if idx == 8 { "example" } else { "example.org" };
        let family_req = if idx == 8 { 9 } else { 1 };
        let method = if idx == 9 { 1 } else { 0 };
        println!("pub fn test_efs_general_{i}() -> bool:
\tfacets no_gc, fuel
\tvar r: FixedArray[u32,8]=fixed_new()
\tvar buf: FixedArray[u8,80]=fixed_new()
\tr[0]={family}
\tr[1]={kind}
\tr[2]=2
\tr[3]=443
\tr[5]={}
\tr[6]={}
\tr[7]={mask}
\treturn efs_admit_operation(rows: r.as_slice(),text: b\"{name}\",family: {family_req},scheme: 2,port: 443,method: {method},name: b\"{host}\",op: b\"hi\",edit tmp: buf.as_mut_slice())=={ok}",host.len(),name.len());
    }
    let io = FsError::from_io("filesystem", std::io::Error::other("detail"));
    let msg = io.message().unwrap();
    println!("pub fn test_efs_message() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_from_io(context: b\"filesystem\",detail: b\"detail\",edit dst: buf.as_mut_slice())\n\treturn n=={} and gr_eq(a: buf.as_slice().take(n),b: {})",msg.len(),bytes(msg.as_bytes()));
}

pub fn custom() {
    let code = "another.capability";
    let err = FsError::Denied { capability: code };
    let msg = bytes(err.to_string().as_bytes());
    println!("pub fn test_efs_custom_denied() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_message(denied: true,display: true,family: 0,detail: {},edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {msg})",bytes(code.as_bytes()));
    let file = tempfile::tempfile().unwrap();
    let alg = "shä-smAll";
    let msg = bytes(exact_fs::fs_more::digest(file, alg).unwrap_err().as_bytes());
    println!("pub fn test_efs_custom_digest() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_digest_error(alg: {},edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {msg})",bytes(alg.as_bytes()));
}

pub fn failures() {
    use FsError::*;
    let a = "failure é";
    for (i, e) in [
        Denied {
            capability: "fs.read",
        },
        NotFound(a.into()),
        IsDirectory(a.into()),
        PermissionDenied(a.into()),
        Locked(a.into()),
        OutsideRoot(a.into()),
        Unavailable(a.into()),
        InvalidArgument(a.into()),
        FsError::failed(a),
        Denied {
            capability: "fs.write",
        },
        Denied {
            capability: "sqlite.open",
        },
        FsError::failed(exact_fs::RESULT_LIMIT),
    ]
    .into_iter()
    .enumerate()
    {
        let tag = match e {
            Denied { .. } => 1,
            NotFound(_) => 2,
            IsDirectory(_) => 3,
            PermissionDenied(_) => 4,
            Locked(_) => 5,
            OutsideRoot(_) => 6,
            Unavailable(_) => 7,
            InvalidArgument(_) => 8,
            Io(_) => 9,
        };
        let payload = match e {
            Denied {
                capability: "fs.read",
            } => 3,
            Denied {
                capability: "fs.write",
            } => 4,
            Denied { .. } => 6,
            Io(ref msg) if msg == exact_fs::RESULT_LIMIT => u32::MAX,
            _ => a.len() as u32,
        };
        let len = e.message().map_or(u64::MAX, |m| m.len() as u64);
        println!("pub fn test_efs_failure_{i}() -> bool:\n\tfacets no_gc\n\tlet view=efs_failure_view(status: {},family: 0,length: {})\n\treturn (view>>32)=={tag} and as_u32(view)=={payload} and efs_detail(denied: {},length: {})=={len}",i+1,a.len(),tag==1,e.to_string().len());
    }
}

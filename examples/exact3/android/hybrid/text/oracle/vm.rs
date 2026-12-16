// The text owner's mock table already implements all shaper operations.
// Supply the extra slots used to find the SDK and the session shaper.
extern "C" fn sdk_class(e: Table, name: *const c_char) -> Obj {
    let name = unsafe { CStr::from_ptr(name) }.to_bytes_with_nul();
    host(|h| h.reference(e, 6 + 1000, 40, &bytes(name)))
}

fn field(e: Table, o: Obj, n: *const c_char, s: *const c_char, slot: u64, id: u32) -> Obj {
    let mut args = vec![o as u64];
    args.extend(bytes(unsafe { CStr::from_ptr(n) }.to_bytes_with_nul()));
    args.extend(bytes(unsafe { CStr::from_ptr(s) }.to_bytes_with_nul()));
    host(|h| h.reference(e, slot, id, &args))
}

extern "C" fn sdk_field(e: Table, obj: Obj, n: *const c_char, s: *const c_char) -> Obj {
    field(e, obj, n, s, 144, 41)
}

extern "C" fn sdk_value(e: Table, obj: Obj, fid: Obj) -> i32 {
    host(|h| {
        let version = if h.fault == 42 { 0 } else { 34 };
        h.event(e, 150, version, &[obj as u64, fid as u64]) as i32
    })
}

extern "C" fn member(e: Table, obj: Obj, n: *const c_char, s: *const c_char) -> Obj {
    field(e, obj, n, s, 94, 43)
}

extern "C" fn object(e: Table, obj: Obj, fid: Obj) -> Obj {
    host(|h| h.reference(e, 95, 44, &[obj as u64, fid as u64]))
}

#[test]
fn tier2_jni_table_roundtrip() {
    let (mut et, vt) = tables();
    // Offset six exists on both tables. Label FindClass as 1006 so
    // the observer can distinguish it from GetEnv on the VM table.
    et[6] = sdk_class as _;
    et[94] = member as _;
    et[95] = object as _;
    et[144] = sdk_field as _;
    et[150] = sdk_value as _;
    let (env, vm): (Table, Table) = (&et.as_ptr(), &vt.as_ptr());
    let bytes = contract::compile("component App\n  view\n    box\n")
        .expect("compile JNI boot plan")
        .encode();
    let mut traces = String::new();
    for fault in [0, 1, 2, 3, 10, 11, 12, 13, 14, 40, 41, 42, 43, 44]
        .into_iter()
        .chain(101..=114)
    {
        host(|h| {
            *h = Host {
                env: env as usize,
                vm: vm as usize,
                fault,
                ..Host::default()
            }
        });
        let result = unsafe {
            crate::Session::boot_tier2_jni(
                &bytes,
                1,
                crate::Viewport {
                    width: 390.,
                    height: 844.,
                    font: 16.,
                },
                crate::SafeAreaInsets::default(),
                crate::FixedMeasure,
                if fault == 1 { ptr::null() } else { vm },
                if fault == 2 { ptr::null() } else { env },
                if fault == 3 {
                    ptr::null_mut()
                } else {
                    (H + 50) as Obj
                },
            )
        };
        if fault == 0 {
            assert!(result.is_ok(), "{:?}", result.as_ref().err());
        }
        let error = result.err();
        host(|h| {
            traces.push_str(&serde_json::to_string(&(fault, &error, &h.log)).unwrap());
            traces.push('\n');
        });
    }
    if let Some(trace) = std::env::var_os("AH_TRACE") {
        std::fs::write(
            std::path::Path::new(&trace).with_file_name("boot.jsonl"),
            &traces,
        )
        .unwrap();
    }
    let expected = include_str!("boot.jsonl");
    if std::env::var("AH_MODE").as_deref() != Ok("capture") {
        assert_eq!(traces, expected);
    }
}

#[test]
fn tier2_only_glyph_removals_reach_exgl() {
    use exact_scene::{Removal, Revision, Snapshot};
    let plan = contract::compile("component App\n  view\n    box\n")
        .unwrap()
        .encode();
    let session = crate::Session::boot(
        &plan,
        1,
        crate::Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        crate::SafeAreaInsets::default(),
        crate::FixedMeasure,
    )
    .unwrap();
    let mut revision = Revision::default();
    revision
        .removals
        .push(Removal::new(8, exact_scene::Table::Node as u32));
    revision
        .removals
        .push(Removal::new(42, exact_scene::Table::GlyphLines as u32));
    let mut out = vec![];
    super::encode_glyph_lines_tail(
        &mut out,
        false,
        Some(&revision),
        &Snapshot::default(),
        &session.engine,
        &[],
        &mut super::Tier2DeltaState::default(),
    );
    let expected = [super::GLYPH_TAIL_MAGIC, 0, 0, 1, 42].map(u32::to_le_bytes);
    assert_eq!(out, expected.concat());
}

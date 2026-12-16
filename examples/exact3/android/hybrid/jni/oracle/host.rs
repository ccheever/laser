thread_local! {
    static LENGTH:Cell<i32>=Cell::new(0);
    static TICKET:Cell<i64>=Cell::new(0);
}
extern "C" fn length(_: JNIEnv, _: JArray) -> i32 {
    event(6);
    LENGTH.with(Cell::get)
}
extern "C" fn stamp(_: JNIEnv, _: JLongArray, _: i32, _: i32, p: *const i64) {
    event(4);
    TICKET.with(|t| t.set(unsafe { *p }));
}
extern "C" fn send(_: JNIEnv, _: *const u16, _: i32) -> JString {
    reply(5)
}
extern "C" fn words_region(_: JNIEnv, _: JIntArray, _: i32, len: i32, p: *mut i32) {
    event(11);
    STAGE.with(|s| s.set(11));
    for i in 0..len {
        unsafe {
            *p.add(i as usize) = i - 12;
        }
    }
}
extern "C" fn length_checked(env: JNIEnv, obj: JArray) -> i32 {
    STAGE.with(|s| s.set(6));
    length(env, obj)
}
fn owner() -> Session {
    let bytes = contract::compile(STATIC_APP).unwrap().encode();
    Session::boot(
        &bytes,
        2,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        crate::FixedMeasure,
    )
    .unwrap()
}
fn reset(fail: u8, n: i32) {
    FAIL.with(|f| f.set(fail));
    LENGTH.with(|s| s.set(n));
    STAGE.with(|s| s.set(0));
    EVENTS.with(|e| e.borrow_mut().clear());
    TICKET.with(|t| t.set(-1));
    THROW.with(|v| v.borrow_mut().clear());
}
#[test]
fn ah_vm_clipboard() {
    let mut t = table();
    t[171] = length as _;
    t[212] = stamp as _;
    t[163] = send as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    let nil = ptr::null_mut();
    for scenario in 0..10 {
        let mut session = owner();
        let h = if scenario == 0 {
            0
        } else {
            &mut session as *mut _ as i64
        };
        let arr = if scenario == 1 {
            nil
        } else {
            ptr::dangling_mut()
        };
        let header = session.snapshot.header;
        let writes = &mut session.clipboard;
        writes.observe(crate::clipboard::Mount {
            session: header.session,
            generation: header.generation,
            lifecycle: 1,
            account: 0,
        });
        if scenario != 4 {
            writes.push("a");
        }
        if scenario == 5 {
            assert!(writes.next().is_some());
        }
        let n = match scenario {
            2 => 0,
            3 => 2,
            _ => 1,
        };
        reset(if scenario == 6 { 5 } else { 0 }, n);
        unsafe {
            let result = clipboard::Java_exact_android_ClipboardNative_next(env, nil, h, 1, 0, arr);
            event(!result.is_null() as u8);
            event(TICKET.with(Cell::get) as u8);
            event(session.clipboard.active_ticket() as u8);
            clipboard::Java_exact_android_ClipboardNative_finish(
                env,
                nil,
                h,
                if scenario == 7 { 2 } else { 1 },
                if scenario == 8 { 255 } else { 0 },
            );
            event(session.clipboard.active_ticket() as u8);
        }
        EVENTS.with(|e| observe(21, &[scenario], &e.borrow()));
    }
}
#[test]
fn ah_vm_palette() {
    let mut t = table();
    t[171] = length_checked as _;
    t[203] = words_region as _;
    t[228] = check_lookup as _;
    let v = t.as_ptr();
    let env = &v as JNIEnv;
    let nil = ptr::null_mut();
    let mut session = owner();
    for scenario in 0..9 {
        let h = if scenario == 0 {
            0
        } else {
            &mut session as *mut _ as i64
        };
        let arr = if scenario == 1 {
            nil
        } else {
            ptr::dangling_mut()
        };
        let n = match scenario {
            2 => -1,
            3 => 23,
            4 => 25,
            _ => 24,
        };
        reset(
            match scenario {
                5 => 7,
                6 => 12,
                _ => 0,
            },
            n,
        );
        let result = unsafe {
            dynamic_colours::Java_exact_android_DynamicPaletteNative_setDynamicPalette(
                env, nil, h, arr,
            )
        };
        event(result);
        let message = THROW.with(|v| v.borrow().clone());
        event(message.len() as u8);
        EVENTS.with(|e| observe(22, &[scenario], &e.borrow()));
        if !message.is_empty() {
            let expected = if scenario == 1 {
                "dynamic-palette.null: expected 24 words".to_owned()
            } else {
                format!("dynamic-palette.length: expected 24 words, got {n}")
            };
            assert_eq!(message, expected.as_bytes());
        }
    }
}

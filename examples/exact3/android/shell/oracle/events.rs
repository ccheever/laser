#![allow(unused_macros)]
include!(concat!(
    env!("RUST_TREE"),
    "/android/shell/src/android/events.rs"
));
include!(concat!(env!("ASH_ABI"), "/event_fixture.rs"));

pub fn emit() {
    use exact_android_shell::boundary::{BOUNDARY_ENTRIES, BOUNDARY_FINGERPRINT};
    let table = BOUNDARY_ENTRIES
        .iter()
        .flat_map(|row| [row.name, row.signature, row.parameters, row.units])
        .map(|s| format!("{s}\\x00"))
        .collect::<String>();
    println!("pub fn test_ash_boundary() -> bool:\n\tfacets fuel\n\tlet rows=b\"{table}\"\n\tfor i in 0..<rows.len:\n\t\tif ash_boundary_byte(i)!=as_u32(rows[i]): return false\n\treturn ash_boundary_byte(rows.len)==256 and ash_fingerprint()=={BOUNDARY_FINGERPRINT}");
    println!("pub fn test_ash_events() -> bool:");
    for code in [
        0, 18, 19, 20, 21, 22, 23, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108,
        109, 110, 111,
    ] {
        println!(
            "\tif ash_button({code})!={}: return false",
            android_gamepad_button(code).unwrap_or(255)
        );
    }
    for source in [0x101, 0x401, 0x201, 0x01000010] {
        for (connected, code, action, repeat_count, flags) in [
            (true, 96, 0, 0, 0),
            (true, 96, 0, 1, 0),
            (false, 96, 0, 0, 0),
            (true, 96, 1, 0, 0),
            (true, 96, 1, 0, 32),
            (true, 96, 2, 0, 0),
            (true, 29, 0, 0, 0),
        ] {
            let e = Key {
                source,
                key_code: code,
                action,
                repeat_count,
                flags,
                ..key_event()
            };
            let mut claimed = false;
            let mut posted = None;
            let accepted = decode_world_key!(
                e,
                connected,
                |_| {
                    claimed = true;
                    true
                },
                |v| {
                    posted = Some(v);
                    true
                }
            );
            let request = match posted {
                Some(crate::Input::Key(k)) => match k.phase {
                    crate::Phase::Down if claimed => 1,
                    crate::Phase::Down => 2,
                    crate::Phase::Up => 3,
                    crate::Phase::Cancel => 4,
                    _ => unreachable!(),
                },
                Some(crate::Input::PadButton(p)) => {
                    if p.down {
                        6
                    } else {
                        7
                    }
                }
                None if accepted => 5,
                None => 0,
                _ => unreachable!(),
            };
            println!("\tif ash_event_key(controller: ash_controller({source}), connected: {connected}, action: {action}, code: {code}, repeats: {repeat_count}, canceled: {})!={request}: return false",flags!=0);
        }
    }
    for (source, connected) in [(0x1002, true), (0x01000010, true), (0x01000000, false)] {
        let mut reads = vec![];
        let accepted = decode_pad_axes(
            source,
            connected,
            19,
            12,
            |i| {
                reads.push(i);
                0.
            },
            |_| true,
        );
        println!(
            "\tif ash_joystick(source: {source}, connected: {connected})!={accepted}: return false"
        );
        if accepted {
            let mut reads = reads.into_iter();
            for i in 0..6 {
                println!(
                    "\tif ash_axis({i})!={}: return false",
                    reads.next().unwrap()
                );
                let next = if i >= 4 { reads.next().unwrap() } else { 0 };
                println!(
                    "\tif ash_axis_reply(index: {i}, bits: 0, retry: false)!={next}: return false"
                );
            }
            assert!(reads.next().is_none());
        }
    }
    println!("\treturn true");
    let (main, _frame) = exact_android_shell::ShellCrossing::<()>::new().split();
    let mut surface = exact_android_shell::boundary::Surface::open(
        main,
        || (0, 0),
        std::sync::Arc::new(|_| {}),
        |_| Ok(()),
    )
    .unwrap();
    println!("pub fn test_ash_extents() -> bool:");
    for open in [true, false] {
        println!(
            "\tif ash_retain(open: {open}, holders: 0)!={}: return false",
            surface.retains_handle(open)
        );
    }
    surface.created(1, Some(()), (1, 1));
    println!(
        "\tif ash_retain(open: false, holders: 1)!={}: return false",
        surface.retains_handle(false)
    );
    for (w, h) in [
        (-1, 0),
        (0, -1),
        (0, 1),
        (1, 0),
        (8193, 1),
        (8192, 1),
        (1, 8192),
    ] {
        use exact_android_shell::boundary::ExtentRefusal::*;
        let code = match surface.changed(1, w, h, 2., 0) {
            Ok(()) => 0,
            Err(Negative) => 1,
            Err(UnsupportedExtent) => 2,
            _ => unreachable!(),
        };
        println!("\tif ash_change(width: {w}, height: {h})!={code}: return false");
    }
    println!("\tvar rects: FixedArray[i32, 16]=fixed_new()");
    for i in 0..=16 {
        let mut sides = [[0; 4]; 4];
        if i > 0 {
            println!("\trects[{}]=0", i - 1);
        }
        if i < 16 {
            sides[i / 4][i % 4] = -1;
            println!("\trects[{i}]=-1");
        }
        let ok = surface.insets(sides, 2., 0).is_ok();
        println!("\tif ash_insets(rects.as_slice())!={ok}: return false");
    }
    println!("\treturn true");
}

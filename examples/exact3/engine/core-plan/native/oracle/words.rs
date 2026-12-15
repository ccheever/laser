use exact_core_plan::native_tables as t;

fn word(s: &str) {
    let mask = [
        t::appkit_settings_shortcut(s),
        t::appkit_window_name(s),
        t::is_alertdialog_role(s),
        t::is_popover_command(s),
        t::is_popover_hide_action(s),
    ]
    .iter()
    .enumerate()
    .fold(0, |m, (i, b)| m | ((*b as u32) << i));
    let hex: String = s.bytes().map(|b| format!("{b:02x}")).collect();
    println!("word\t{hex}\t{mask}");
}

fn main() {
    for s in [
        "",
        "hide",
        "HiDE",
        "hide ",
        "alertdialog",
        "Alertdialog",
        "_",
        "_A",
        "-popover",
        "Ä-pOpOvEr",
        "show-popover ",
        "popover",
        "window-",
        "window-09",
        "window-0",
        "window-9",
        "window-/",
        "window-:",
        "window-9x",
        "window-９",
        "Window-2",
        "cmd+,",
        "CoMMand+CoMmA",
        "MeTa+,",
        "xx cmd+comma extra",
        "cmd++comma",
        "+,",
        "cmd+",
        "cmd+,x",
        "mEtA,",
        "cmd +,",
        "cmd+,\tmeta+a",
        "@CMD+,",
        "META+Comma\u{85}z",
        "A+COMMA",
        "Z+COMMA",
        "@+COMMA",
        "[+COMMA",
        "command+comma+",
        "control+comma",
    ] {
        word(s);
    }
    for c in [
        9, 10, 11, 12, 13, 32, 0x85, 160, 0x1680, 0x2000, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f,
        0x3000, 0x200b,
    ] {
        word(&format!("other{}cmd+,", char::from_u32(c).unwrap()));
    }
    let mut seed = 0x5eeda123u32;
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes = b"command+comma".to_vec();
        for (i, c) in bytes.iter_mut().enumerate() {
            if (seed >> i) & 1 != 0 {
                c.make_ascii_uppercase();
            }
        }
        if seed >> 31 == 1 {
            bytes[seed as usize % 13] = b'x';
        }
        word(std::str::from_utf8(&bytes).unwrap());
    }
    for i in 0..8 {
        let (a, b, c) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
        println!(
            "root\t{a}\t{b}\t{c}\t{}\t{}",
            t::uikit_refuses_popover_root(a, b),
            t::uikit_admits_popover_close(a, b, c)
        );
    }
}

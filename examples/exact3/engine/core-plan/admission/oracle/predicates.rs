use exact_core_plan::*;
use exact_plan::*;
include!("abi/admission.rs");

fn links(mask: u32, bits: u32) -> Links {
    let mut styles = SCALAR_STYLES;
    if bits & 2 != 0 {
        styles.bind = Some(bind_scalar_style)
    }
    styles.paint = match (bits >> 2) & 3 {
        1 => Some(&paint::FIXED),
        3 => Some(&paint::BOUND),
        _ => None,
    };
    Links {
        product: None,
        clipboard: None,
        opcodes: |_| false,
        property_mask: mask,
        body: |_| unreachable!(),
        layout: None,
        style_column: None,
        run: if bits & 16 != 0 {
            Some(exact_core_eval::run)
        } else {
            None
        },
        styles: if bits & 1 != 0 {
            Some(Box::leak(Box::new(styles)))
        } else {
            None
        },
        columns: if bits & 32 != 0 { Some(&COLUMNS) } else { None },
        data: if bits & 64 != 0 {
            Some(SCHEDULED_HTTP_SENDS)
        } else {
            None
        },
        routes: None,
        regions: None,
        clips: None,
        fetches: None,
        theme: None,
        native: None,
    }
}

fn main() {
    let mut p = Plan::default();
    let id = StrId(0);
    p.strings.push("");
    p.views.push(ViewsRow {
        tag: id,
        extension: id,
        package: id,
        displayed: false,
        binds: id,
        agent: id,
    });
    let names = [
        "",
        "opcode.Send",
        "opcode.Send.",
        "opcode.FailureMutation",
        "opcode.FailureResource",
        "opcode.FailureMoreResource",
        "opcode.FailureMoreResource.",
        "opcode.FailureMutationx",
        "local",
        "local/",
        "local/🎵",
        "localx",
        "hideWindow",
        "setWindowOpacity",
        "exitFullscreen",
        "exitFullScreen",
        "hideWindow.",
        "command.setRootFontSize",
        "command.setRootFontSize.",
        "opcode.Str",
        "opcode.Number",
        "opcode.Return",
        "opcode.",
        "prop.",
        "prop.text",
        "prop.text.",
        "prop",
        "opcode.Send\0",
        "local/\n",
    ];
    let mut seed = 0xa43b8e1du32;
    let mut total = 0;
    for i in 0..1_000_000usize {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = String::from(
            names[if i < names.len() {
                i
            } else {
                seed as usize % names.len()
            }],
        );
        if i >= names.len() {
            match i % 5 {
                0 => s.push(char::from((seed >> 8) as u8)),
                1 => s.insert(0, char::from((seed >> 16) as u8)),
                2 => s.push_str(&format!(".{seed}")),
                3 => {
                    s.pop();
                }
                _ => (),
            }
        }
        let usage = Counts::from([(s.clone(), i % 2)]);
        p.strings.set(0, s.clone());
        let bytes = s.as_bytes();
        let flag = match (
            needs_session(&p, &usage, |_| false),
            needs_session(&p, &usage, |_| true),
        ) {
            (true, _) => 1,
            (_, true) => 2,
            _ => 0,
        };
        let send = uses_data(&p, &usage);
        let failure = needs_failure_records(&usage);
        let font = sets_root_font(&usage);
        let command = appkit_command(&s);
        assert_eq!(
            (
                ffi::cp_admission_usage(bytes).unwrap(),
                ffi::cp_uses_data(0, 0, bytes, bytes).unwrap(),
                ffi::cp_needs_failure_records(bytes).unwrap(),
                ffi::cp_sets_root_font(bytes).unwrap(),
                ffi::cp_appkit_command(bytes).unwrap()
            ),
            (flag, send, failure, font, command),
            "{s:?}"
        );
        if i < names.len() {
            let hex = bytes
                .iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            println!(
                "S cp_uses_data(resources:0,fetches:0,key:b\"{hex}\",package:b\"{hex}\")=={send}"
            );
            println!("S cp_needs_failure_records(b\"{hex}\")=={failure}");
            println!("L cp_appkit_command(b\"{hex}\")=={command}");
            println!("L cp_sets_root_font(b\"{hex}\")=={font}");
        }
        total += 1;
    }
    eprintln!("{total}");
    for resources in 0..=1 {
        for fetches in 0..=1 {
            p.resources.clear();
            p.fetches.clear();
            if resources != 0 {
                p.resources.push(ResourcesRow {
                    name: id,
                    source: id,
                    args: Default::default(),
                    context: 0,
                    ty: TypesId(0),
                    initial: Default::default(),
                    initial_args: Default::default(),
                    reader: false,
                    placeholder: None,
                    placeholder_value: Default::default(),
                    each: Default::default(),
                    transient: false,
                    keep: false,
                    gate: Default::default(),
                })
            }
            if fetches != 0 {
                p.fetches.push(FetchesRow {
                    source: SourcesId(0),
                    method: id,
                    url: id,
                    origin: id,
                    params: Default::default(),
                    headers: Default::default(),
                    body: id,
                    document: id,
                    pointer: id,
                })
            }
            println!(
                "S cp_needs_data(resources:{resources},fetches:{fetches})=={}",
                needs_data(&p)
            );
            println!("S cp_uses_data(resources:{resources},fetches:{fetches},key:b\"\",package:b\"\")=={}",uses_data(&p,&Counts::new()));
        }
    }
    for kind in [BindingKind::Prop, BindingKind::Style] {
        for id in [0, 14, 15, 16, 20, 21, 22, 32, 33, 34, 259, u16::MAX] {
            *p.bindings.to_mut() = vec![BindingsRow {
                kind,
                id,
                expr: Default::default(),
                written: false,
            }];
            println!(
                "L cp_needs_property_words(prop:{},id:{id},native:false)=={}",
                kind == BindingKind::Prop,
                needs_property_words(&p)
            );
        }
    }
    for mask in [0, 1, 2, 4, 524288, 524290, 127, 128, u32::MAX] {
        let l = links(mask, 0);
        println!(
            "L cp_links_admitted_tables_mask({mask})=={}",
            l.admitted_tables_mask()
        );
        for linked in [true, false] {
            println!(
                "L cp_links_with_clipboard_writer(mask:{mask},linked:{linked})=={}",
                l.with_clipboard_writer(linked).property_mask
            );
        }
    }
    for bits in 0..128 {
        let mask = if bits % 3 == 0 { u32::MAX } else { bits };
        let l = links(mask, bits);
        let flag = |n: u32| bits & n != 0;
        println!("L cp_links_selection(mask:{mask},styles:{},bind:{},paint:{},paint_bind:{},baked:false,borders:false,run:{},columns:{},schedule:{})=={}",flag(1),flag(2),flag(4),flag(8),flag(16),flag(32),flag(64),l.selection());
    }
}

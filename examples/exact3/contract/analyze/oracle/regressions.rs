use super::{ca::*, emit, footprints, hex, suggestions, Doc};
use contract_syntax::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn cases() {
    for src in [
        "component App\n  view\n    Child(k=\"Meta+a\0b\")\ncomponent Child\n  props\n    k: string\n  view\n    button \"go\" aria-keyshortcuts=k\n",
        "component App\n  state f = true\n  view\n    button \"go\" aria-keyshortcuts=(f ? \"Meta+a\0b\" : \"Meta+c\") action=\"fire\"\n",
    ] {
        let f=parse(src).unwrap();
        let errors=check_windows_shortcuts(&f);
        assert!(!errors.is_empty());
        emit(15,&Doc::file(&f),errors);
    }
    let f =
        parse("component App\n  view\n    button \"go\" aria-keyshortcuts=\"a\" action=\"fire\"\n")
            .unwrap();
    let m = BTreeMap::from([(
        "surf\0y".into(),
        BTreeMap::from([("KeyA".into(), vec!["act\0x".into()])]),
    )]);
    let errors = check_shortcut_keys(&f, &m);
    assert!(!errors.is_empty());
    emit(16, &Doc::world(&f, &m), errors);

    for prefix in [
        "app App uses [http(\"bad\0origin\")]",
        "app App uses [clipboard]\nsource s() as shape number\n  url \"bad\0url\"",
        "app App uses [clipboard]\nsource s() as shape number\n  url \"https://example\0.com/api\"",
        "app App uses [http(\"https://EXAMPLE\0.com:443\")]\nsource s() as shape number\n  url \"https://example\0.com/api\"",
    ] {
        let f=parse(&format!("{prefix}\ncomponent App\n  view\n    text \"ok\"\n")).unwrap();
        let ck=contract_types::check(&f,|_|false).unwrap();
        let d=Doc::checked(&ck);
        let errs=check_all(&ck).err().unwrap_or_default();
        if !prefix.contains("EXAMPLE"){assert!(errs[0].message.contains('\0'))}
        emit(7,&d,errs);
        emit(8,&d,check(&ck).err().into_iter().collect());
    }
    let mut fp = ProgramFootprints::default();
    for name in ["a\0b", "x\"y\n\u{301}", "\0\t\r\\\u{7f}\u{200b}☃"] {
        footprints::local(&fp, &BTreeSet::from([name.into()]));
    }
    for name in ["C\"1\n", "C\\2\u{301}", "C\0"] {
        fp.components
            .entry(name.into())
            .or_default()
            .owned_slots
            .insert("s".into());
        footprints::local(&fp, &BTreeSet::from(["s".into()]));
    }
    let mut fp = ProgramFootprints::default();
    for name in ["act\0x", ""] {
        footprints::frame(&fp, &PropertyKind::After(name.into()), &[]);
    }
    fp.clock.unresolved = vec!["r\"\0".into()];
    footprints::frame(&fp, &PropertyKind::Clock, &[]);
    for (slot, link) in [("s\0", "x\0y"), ("", "")] {
        let a = fp.actions.entry("go".into()).or_default();
        a.writes = BTreeMap::from([(slot.into(), vec!["go".into(), link.into()])]);
        let k = PropertyKind::After("go".into());
        footprints::frame(&fp, &k, &[]);
        footprints::frame(&fp, &k, &[slot.into()]);
    }
    let at = Span::point(4, 3);
    let err = AnalyzeError {
        id: "analyze-x",
        span: at,
        message: "m\0sg".into(),
        related: vec![Related {
            span: at,
            note: "n\0te".into(),
        }],
    };
    let mut d = Doc::new();
    d.open(255, err.id, at);
    d.leaf(1, &err.message, at);
    d.leaf(2, &err.related[0].note, at);
    d.close();
    println!("23:{}:{}", hex(&d.data), hex(err.to_string().as_bytes()));
    suggestions::arm_cases();
    for src in ["exactTime", "exactTimes"] {
        let f = parse(&format!(
            "component App\n  resource tick = {src}() as shape number\n  view\n    text \"ok\"\n"
        ))
        .unwrap();
        footprints::table(&f, &expand(&f).unwrap());
    }
    for caps in [
        "audio, camera, clipboard, files, haptics, midi, share, wakelock, window",
        "camera",
    ] {
        let mut f=parse(&format!("app App uses [{caps}]\ncomponent App\n  state n = 1\n  action go\n    n = 2\n  view\n    text n\n")).unwrap();
        let ck = contract_types::check(&f, |_| false).unwrap();
        let (types, mut expanded) = (ck.types, ck.expanded);
        let c = &mut f.components[0];
        for cmd in [
            "playSound",
            "playSounds",
            "stopSounds",
            "setSounds",
            "copyText",
            "saveFile",
            "showOpenFilePicker",
            "showDirectoryPicker",
            "showSaveFilePicker",
            "requestPermission",
            "showPicker",
            "haptic",
            "requestMIDIAccess",
            "sendMIDI",
            "openURL",
            "share",
            "openWindow",
            "setWindowOpacity",
            "hideWindow",
            "requestFullscreen",
            "exitFullscreen",
            "requestPictureInPicture",
            "exitPictureInPicture",
            "openDevTools",
        ] {
            let span = Span::point(c.actions[0].body.len() as u32 + 10, 1);
            c.actions[0].body.push(Stmt::Command {
                name: cmd.into(),
                args: vec![],
                span,
            });
        }
        expanded.root = c.clone();
        let ck = contract_types::Checked {
            file: &f,
            types,
            expanded,
        };
        emit(
            7,
            &Doc::checked(&ck),
            check_all(&ck).err().unwrap_or_default(),
        );
    }
    for chord in [
        "Escape",
        "Delete",
        "Insert",
        "Backspace",
        "Tab",
        "ArrowUp",
        "ArrowLeft",
        "ArrowRight",
        "F:",
        "F/",
        "F1:",
        "F09",
        "F:0",
        "Meta+Meta+a",
        "Control+Control+b",
    ] {
        super::chord_case(chord);
    }
    for keys in [
        "Meta+Meta+a",
        "Meta+Shift+Shift+b",
        "Meta+Control+c",
        "Meta+Meta+a Control+a",
    ] {
        let f=parse(&format!("component App\n  view\n    button \"go\" aria-keyshortcuts=\"{keys}\" action=\"fire\"\n")).unwrap();
        emit(15, &Doc::file(&f), check_windows_shortcuts(&f));
    }
}

use contract::{CompileError, Manifest};
use contract_syntax::Span;
mod controls;
mod orientationlock;
mod picker;
mod terminal;
mod view;
mod snapshot {
    use super::*;
    use contract::snapshot::admits;
    include!("refusal.rs");
    pub mod values;
}
use view::View;
fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn result(v: &View, check: Result<(), Vec<CompileError>>) -> Vec<u8> {
    let mut out = vec![];
    for e in check.err().unwrap_or_default() {
        assert!(e.file.is_none() && e.related.is_empty());
        let p = out.len();
        let idx = v.spans.iter().position(|s| *s == e.span).unwrap();
        out.extend([0; 4]);
        out.extend(view::size(idx).to_le_bytes());
        out.extend(e.id.as_bytes());
        out.push(0);
        out.extend(e.message.as_bytes());
        let n = view::size(out.len());
        out[p..p + 4].copy_from_slice(&n.to_le_bytes());
    }
    out
}
fn check(profile: u8, src: &str, m: Manifest) {
    let f = contract_syntax::parse(src).unwrap_or_else(|e| panic!("{e:?} {src}"));
    let v = View::file(&f, if profile >= 7 { 2 } else { profile });
    let (arg, answer) = match profile {
        1 => (
            m.json["orientation"]
                .as_str()
                .unwrap_or("")
                .as_bytes()
                .to_owned(),
            orientationlock::check_manifest(&f, &m),
        ),
        2 | 7 | 8 => (View::manifest(&m), picker::check_manifest(&f, &m)),
        3 => (vec![], terminal::check(&f)),
        4 => (vec![], contract::watch::check(&f)),
        _ => unreachable!(),
    };
    println!(
        "{}\t{}\t{}\t{}",
        profile,
        hex(&v.data),
        hex(&arg),
        hex(&result(&v, answer))
    );
}
fn orient(src: &str, word: Option<&str>) {
    check(
        1,
        src,
        Manifest {
            json: serde_json::json!({"orientation":word}),
            ..Default::default()
        },
    );
}
include!("fixtures.rs");
fn main() {
    fixtures();
    orient("component A\n  view\n    dialog\n      text \"a\"\n    dialog orientationlock=\"portrait\"\n",None);
    watch_entries();
    watch_paths();
    for prefix in [
        "",
        ":disabled ",
        ":checked ",
        ":hover ",
        ":active ",
        ":focus-visible ",
        ":other ",
        ":checked :disabled ",
    ] {
        for row in ["", "color", "naïve", ":checked width"] {
            let raw = format!("{prefix}{row}");
            let want = view::size(view::plain_index(&raw));
            println!("0\t{}\t\t{}", hex(raw.as_bytes()), hex(&want.to_le_bytes()));
        }
    }
    picker_cases();
    watches();
    for tag in [
        "canvas", "audio", "video", "iframe", "svg", "picture", "text",
    ] {
        check(
            3,
            &format!("component A\n  view\n    {tag} width=1.25 padding=\".5CH 2lh 3px\"\n"),
            Manifest::default(),
        );
    }
    for word in [
        "",
        "0",
        "auto",
        "100%",
        "   5e1ch",
        "1.ch",
        "space.md",
        "radius.full",
        "none",
        "min-content",
        "fit-content",
        "max-content",
        "1px",
        "2lh\u{2003}3px",
    ] {
        check(
            3,
            &format!("component A\n  view\n    column width=\"{word}\"\n"),
            Manifest::default(),
        );
    }
    check(
        3,
        "component A\n  view\n    column width=(true ? \"1lh\" : 2)\n",
        Manifest::default(),
    );
    let choices = [
        "portrait",
        "landscape",
        "any",
        "natural",
        "portrait-primary",
        "portrait-secondary",
        "landscape-primary",
        "landscape-secondary",
        "current",
        "none",
        "invalid",
    ];
    let mut seed = 0x1069u32;
    for allowed in choices {
        for lock in choices {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let tag = ["column", "dialog", "column popover=\"auto\""][(seed % 3) as usize];
            orient(&format!("component A\n  view\n    {tag}\n      text \"x\" orientationlock=\"{lock}\"\n    column orientationlock=\"{lock}\"\n"),Some(allowed));
        }
    }
}

fn picker_cases() {
    // Test the subtype alphabet with no manifest declaration to mask a miss.
    for token in [
        "image/x_y", "video/a_b", "image/_", "video/*.+-_", "image/x^y",
        "video/a`b", "image/x_y, video/a_b", "image/x_y, image/x^y",
    ] {
        check(
            2,
            &format!("component A\n  view\n    input type=\"file\" accept=\"{token}\"\n"),
            Manifest::default(),
        );
    }
    check(2, "component App\n  action pick\n    if true\n      showPicker(\"other\")\n    else\n      showPicker(\"again\")\n  view\n    column\n", Manifest::default());
    let src="component A\n  action open\n    showPicker(\"pick\")\n  view\n    input type=\"FiLe\" id=\"pick\" accept=\" IMAGE/png,video/*, .txt, ,audio/wav, */*, image/x@,video/, .PDF \"\n";
    for handlers in [
        serde_json::json!(null),
        serde_json::json!({}),
        serde_json::json!([{},{"accept":true},{"accept":{"Text/Plain":[".TXT",2,".TXT"],"Audio/WAV":false}},{"accept":{"X/Ü":[".PDF"]}}]),
    ] {
        let m = Manifest {
            json: serde_json::json!({"file_handlers":handlers}),
            ..Default::default()
        };
        let mut names = Vec::new();
        for name in contract::picker::handled(&m) {
            names.extend(view::size(name.len()).to_le_bytes());
            names.extend(name.as_bytes());
        }
        println!("5\t\t{}\t{}", hex(&View::manifest(&m)), hex(&names));
        check(2, src, m);
    }
    check(
        2,
        &src.replace("id=\"pick\"", "testId=\"pick\""),
        Manifest::default(),
    );
    check(
        2,
        &src.replace("id=\"pick\"", "id=\"wrong\""),
        Manifest::default(),
    );
    check(
        2,
        &src.replace("id=\"pick\"", "id=variable"),
        Manifest::default(),
    );
    check(2, &src.replace("FiLe", "text"), Manifest::default());
    check(
        2,
        &src.replace("showPicker(\"pick\")", "showPicker(other)"),
        Manifest::default(),
    );
    for action in [
        "/",
        "/?q",
        "/#x",
        "/share",
        "/share/?foo",
        "/share/#a",
        "/share/",
        "/other",
        "/other/",
        "/items/123",
        "/items/",
        "/items/abc/def",
        "/a/../share",
        "/share?x=1",
    ] {
        let m = Manifest {
            json: serde_json::json!({"share_target":{"action":action}}),
            ..Default::default()
        };
        check(2,&format!("routes nav\n  tab home \"/\"\n  tab share \"/share\"\n  tab item \"/items/:id\"\n{src}"),m.clone());
        if matches!(action, "/" | "/?q" | "/#x") {
            check(
                2,
                &format!("routes nav\n  tab share \"/share\"\n{src}"),
                m.clone(),
            );
        }
        check(2, &src.replace("id=\"pick\"", ""), m);
    }
}

// Equal source text at distinct spans must survive. Reusing the same
// syntax node must coalesce the diagnostics with identical span and text.
fn repeated_watch(node: &str, id: &str) {
    let src = format!("component A\n  view\n    {node}\n    {node}\n");
    let mut file = contract_syntax::parse(&src).unwrap();
    for same_span in [false, true] {
        if same_span {
            let nodes = &mut file.components[0].view;
            nodes[1] = nodes[0].clone();
        }
        let v = View::file(&file, 4);
        let errors = contract::watch::check(&file).unwrap_err();
        assert_eq!(errors.len(), if same_span { 1 } else { 2 }, "{id}");
        assert!(errors.iter().all(|e| e.id == id));
        println!("4\t{}\t\t{}", hex(&v.data), hex(&result(&v, Err(errors))));
    }
}

fn watches() {
    repeated_watch(r#"image "https://example.com/a.png""#, "watch-image");
    repeated_watch(r#"column class="Bad""#, "watch-class");
    check(4, "style Shared\n  width=10\nstyle hatch\n  width=20\ncomponent A\n  view\n    column class=Shared\n", Manifest::default());
    check(
        4,
        "component A\n  view\n    column\n      class\n",
        Manifest::default(),
    );
    for tag in [
        "view", "box", "row", "column", "text", "image", "link", "main", "section", "header",
        "footer", "article", "aside", "hr", "time", "progress", "scroll", "button", "input",
        "canvas", "unknown",
    ] {
        check(
            4,
            &format!("component A\n  view\n    {tag}\n"),
            Manifest::default(),
        );
    }
    for a in [
        "hatch=on",
        "class=\"A\"",
        "class=(on ? Bad : 5)",
        "surface=draw",
        "metadata=track",
        "overflow-x=width",
        "overflow-x=\" auto \"",
        "width=\"env(top)\"",
        "width=(on ? \"calc(5)\" : 0)",
        "width=`calc(${x})`",
        "dataTransfer=data",
        "draggable=true",
        "press=on",
        "input=on",
        "navigate=go",
        "box-shadow=\"env(x)\"",
    ] {
        check(
            4,
            &format!("component A\n  view\n    column {a}\n"),
            Manifest::default(),
        );
    }
    for path in [
        "",
        "/",
        "app:/",
        "app:/a",
        "a/..",
        "../foo",
        "a/../b",
        "a/..b",
        "symbol:",
        "x:y",
        "app://a",
        "local.jpg",
    ] {
        check(
            4,
            &format!("component A\n  view\n    image \"{path}\"\n"),
            Manifest::default(),
        );
    }
}

fn control(view: &str, targets: &str) {
    let m = Manifest {
        json: serde_json::from_str(&format!("{{\"host\":{{{targets}}}}}")).unwrap(),
        ..Default::default()
    };
    check(7, view, m);
}
fn wakelock(view: &str) {
    check(8, view, Manifest::default());
}

fn watch_entries() {
    let src = "component Root\n  view\n    text \"hi\"\n";
    let dir = std::env::temp_dir().join(format!("profile-entry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("app.json"),
        r#"{"name":"W","app":{"id":"dev.exact.w","name":"W"}}"#,
    )
    .unwrap();
    std::fs::write(dir.join("watch.contract"), src).unwrap();
    for component in ["Root", "Other"] {
        let entry = Manifest {
            json: serde_json::json!({"watch":{"source":"watch.contract","component":component}}),
            ..Default::default()
        }
        .watch()
        .unwrap()
        .unwrap();
        let mut check = contract::compile_watch(&dir, &entry).map(|_| ());
        if let Err(errors) = &mut check {
            for e in errors {
                assert_eq!(e.file.take().unwrap().as_ref(), dir.join("watch.contract"));
            }
        }
        let view = View::file(&contract_syntax::parse(src).unwrap(), 4);
        println!(
            "6\t{}\t{}\t{}",
            hex(&view.data),
            hex(component.as_bytes()),
            hex(&result(&view, check))
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}

fn watch_paths() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    for app in [b"".as_slice(), b"/", b"/a/b", b"/a/b/", b"../x", b"\xff"] {
        let dir = Path::new(OsStr::from_bytes(app));
        for name in ["", "w", "./watch.contract", "/other", "sub/é", "../a"] {
            let source = dir.join(name);
            let src = source.as_os_str().as_bytes();
            let mut expected = view::size(src.len()).to_le_bytes().to_vec();
            expected.extend(src);
            expected.extend(dir.join("app.json").as_os_str().as_bytes());
            println!(
                "9\t{}\t{}\t{}",
                hex(app),
                hex(name.as_bytes()),
                hex(&expected)
            );
        }
    }
}

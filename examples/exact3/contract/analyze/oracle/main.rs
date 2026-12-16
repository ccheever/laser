mod generated_suggestions;
mod scopes;
#[path="adapter/shallow.rs"] mod shallow;
mod projection;
#[path="adapter/pack.rs"] mod pack;
mod round5;
mod round4;
mod wrappers;
mod generated;
mod regressions;
mod passes;
mod audit;
mod extra;
mod footprints;
mod suggestions;
use ca::{ActionFootprint, EffectFootprint, ProgramFootprints};
#[cfg(ca_bench)]
mod bench;
#[path = "adapter/tables.rs"]
mod tables;
#[path = "adapter/wire.rs"]
mod wire;
use contract_analyze as ca;
use std::fmt::Write;
use wire::Doc;
fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(s, "{b:02x}").unwrap()
    }
    s
}
fn emit(op: u32, d: &Doc, errors: Vec<ca::AnalyzeError>) {
    let mut out = Vec::new();
    for e in errors {
        for (id, span, msg) in std::iter::once((e.id, e.span, e.message))
            .chain(e.related.into_iter().map(|r| ("", r.span, r.note)))
        {
            out.extend(id.as_bytes());
            out.push(0);
            let index = d
                .spans
                .iter()
                .position(|&s| s == span)
                .expect("missing span");
            out.extend(u32::try_from(index).unwrap().to_le_bytes());
            out.extend(msg.bytes().map(|b| if b==0 {254} else {b}));
            out.push(0);
        }
    }
    println!("{op}:{}:{}", hex(&d.data), hex(&out));
}
// The vector suite exercises properties in a whole expanded file. Also
// harvest the narrower public argument list for the adapter controls.
fn property_doc(f: &contract_syntax::File, e: &contract_syntax::Expanded,
                ps: &[contract_syntax::PropertyDecl]) -> Doc {
    if std::env::args().nth(1).as_deref() == Some("--entry-docs") {
        return Doc::properties(&e.root, &f.fns, ps);
    }
    let mut d = Doc::expanded(f, e);
    d.add_properties(ps);
    d
}
fn main() {
    match std::env::args().nth(1).as_deref(){
        Some("--write-urls")=>return generated::urls(false),
        Some("--compare-urls")=>return generated::urls(true),
        Some("--projection")=>return projection::cases(),
        Some("--write-suggestions")=>return generated_suggestions::run(false,1_000_000),
        Some("--compare-suggestions")=>return generated_suggestions::run(true,1_000_000),
        Some("--cycles")=>return suggestions::cycles(),
        Some("--witnesses")=>return suggestions::witnesses(),
        Some("--scope")=>return scopes::cases(),
        Some("--scale")=>return round4::scale(),
        Some("--spans")=>return generated::spans(),
        Some("--write-chords")=>return generated::run(false),
        Some("--compare-chords")=>return generated::run(true),
        _=>{},
    }
    #[cfg(ca_bench)]
    if std::env::args().len() > 1 {
        return bench::bench();
    }
    audit::private_passes();
    audit::breadth();
    audit::guard_cases();
    audit::additions();
    audit::custom_tags();
    audit::composite();
    suggestions::propagation();
    audit::cases();
    audit::handlers();
    audit::clock();
    suggestions::budgets();
    extra::cases();
    extra::boundaries();
    extra::diagnostics();
    extra::malformed();
    footprints::cases();
    {
        use contract_syntax::Span;
        let a = Span::point(5, 19);
        let b = Span::point(3, 4);
        let err = ca::AnalyzeError {
            id: "analyze-x",
            message: "failure".into(),
            span: a,
            related: vec![ca::Related {
                span: b,
                note: "site".into(),
            }],
        };
        let mut doc = Doc::new();
        doc.open(255, err.id, a);
        doc.leaf(1, &err.message, a);
        doc.leaf(2, &err.related[0].note, b);
        doc.close();
        println!("23:{}:{}", hex(&doc.data), hex(err.to_string().as_bytes()))
    }
    for binding in [
        "press=go",
        "press=go(1)",
        "input=go",
        "keydown=go",
        "scroll=go",
        "pan=go",
        "select=go",
        "navigate=go",
        "reorderdrop=go",
        "press=go(1, 2)",
    ] {
        for params in ["", "(x: number, y: number, z: number)"] {
            let src=format!("component App\n  state n = 1\n  action go{params}\n    n = 2\n  view\n    button \"go\" {binding}\n");
            let f = contract_syntax::parse(&src).unwrap();
            let ck = contract_types::check(&f, |_| false).unwrap();
            emit(
                7,
                &Doc::checked(&ck),
                ca::check_all(&ck).err().unwrap_or_default(),
            )
        }
    }
    suggestions::cases();
    let app = "component App:\n  view:\n    text \"ok\"\n";
    let mut state = 7103u32;
    for flags in (0..16).chain((0..8).map(|_| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 28
    })) {
        let src = format!(
            "{}{}{}",
            if flags & 1 != 0 {
                "app App uses [routes]\n"
            } else {
                ""
            },
            if flags & 2 != 0 {
                "routes nav\n  home \"/\"\n"
            } else {
                ""
            },
            app
        );
        let mut f = contract_syntax::parse(&src).unwrap();
        if flags & 4 != 0 {
            f.components.clear()
        }
        if flags & 8 != 0 {
            f.theme = Some(contract_syntax::ThemeDecl {
                entries: vec![],
                span: contract_syntax::Span::point(20, 1),
            })
        }
        let d = Doc::file(&f);
        for root in [false, true] {
            emit(
                root as u32,
                &d,
                ca::check_routes_root(&f, root).err().into_iter().collect(),
            )
        }
    }
    let dir = std::path::PathBuf::from(std::env::var("RUST_TREE").unwrap())
        .join("contract/cli/tests/fixtures/read-after-write");
    let mut paths: Vec<_> = dir.read_dir().unwrap().map(|x| x.unwrap().path()).collect();
    paths.sort();
    for path in paths {
        let s = std::fs::read_to_string(&path).unwrap();
        let f = contract_syntax::parse(&s).unwrap();
        let checked = contract_types::check(&f, |_| false).unwrap();
        let d = Doc::expanded(&f, &checked.expanded);
        emit(3, &d, ca::read_after_assign(&checked))
    }
    for body in [
        "send saved = keep(count)\n    send saved = keep(count)",
        "send saved = keep(count)\n    saved = none",
        "saved = none\n    send saved = keep(count)",
        "send saved = keep(count)\n    clear()",
        "if count == 1:\n      send saved = keep(count)\n    if count == 2:\n      send saved = keep(count)",
        "if count == 1:\n      send saved = keep(count)\n    send saved = keep(count)",
        "if count == 1:\n      send saved = keep(count)\n    else:\n      saved = none",
        "send saved = keep(count)\n    submit()",
        "if count == 1:\n      send saved = keep(count)\n    if count == 3:\n      count = 2\n    if count == 2:\n      send saved = keep(count)",
        "if count == 1:\n      send saved = keep(count)\n    if count == 3:\n      count = 2\n    if count == 2:\n      saved = none",
        "if count == 1:\n      send saved = keep(count)\n    else:\n      count = 2\n    if count == 2:\n      send saved = keep(count)",
        "if count == 1 && other == 1:\n      send saved = keep(count)\n    if count == 3:\n      count = 2\n    else:\n      other = 2\n    if count == 2 && other == 2:\n      send saved = keep(count)",
    ]{
        let src=format!("component App:
  mutation saved as shape string
  state count = 0
  state other = 0
  action clear:
    saved = none
  action submit:
    send saved = keep(count)
  action go:
    {body}
  view:
    button \"go\" press=go
");
        let f=contract_syntax::parse(&src).unwrap();
        let checked=contract_types::check(&f, |_|false).unwrap();
        let d=Doc::expanded(&f,&checked.expanded);
        emit(7,&Doc::checked(&checked),ca::check_all(&checked).err().unwrap_or_default());
        footprints::table(&f,&checked.expanded);
        emit(5,&d,ca::send_assigned(&checked))
    }
    for binding in ["zero", "one", "one(1)", "two(1)"] {
        for wrap in [false, true] {
            let widget = if wrap { "Wrap" } else { "Button" };
            let extra = if wrap {
                "component Wrap\n  props\n    callback: action\n  view\n    Button(callback=callback)\n"
            } else {
                ""
            };
            let src=format!("component App\n  state n = 0\n  action zero\n    n = 0\n  action one(x: number)\n    n = x\n  action two(x: number, y: number)\n    n = x + y\n  view\n    {widget}(callback={binding})\n{extra}component Button\n  props\n    callback: action\n  view\n    button \"run\" press=callback()\n");
            let f = contract_syntax::parse(&src).unwrap();
            let ck = contract_types::check(&f, |_| false).unwrap();
            emit(
                7,
                &Doc::checked(&ck),
                ca::check_all(&ck).err().unwrap_or_default(),
            )
        }
    }
    for cap in [
        "clipboard",
        "camera",
        "http(\"https://ExAMPLE:443/a\")",
        "http(\"bad\")",
        "other",
    ] {
        let src=format!("app App uses [{cap}]\ncomponent App\n  action copy\n    copyText(\"hi\")\n  view\n    button \"go\" press=copy\n");
        let f = contract_syntax::parse(&src).unwrap();
        let ck = contract_types::check(&f, |_| false).unwrap();
        emit(
            7,
            &Doc::checked(&ck),
            ca::check_all(&ck).err().unwrap_or_default(),
        );
        emit(
            8,
            &Doc::checked(&ck),
            ca::check(&ck).err().into_iter().collect(),
        )
    }
    for args in ["World(a=1)", "World(b=1)", "World(1, 2)", "Other(1)"] {
        let src = format!("component App\n  view\n    canvas surface={args}\n");
        let f = contract_syntax::parse(&src).unwrap();
        let m = std::collections::BTreeMap::from([("World".into(), vec!["a".into()])]);
        emit(
            9,
            &Doc::surfaces(&f, &m),
            ca::check_surface_arguments(&f, &m)
                .err()
                .unwrap_or_default(),
        );
    }
    {
        use contract_syntax::*;
        let f=parse("component App\n  state n = 0\n  derive tick = performanceNow()\n  derive later = tick + 1\n  resource feed = fetch(later) as shape number\n  view\n    text \"ok\"\n").unwrap();
        emit(12, &Doc::file(&f), ca::resource_clock_warnings(&f));
        let e = expand(&f).unwrap();
        for name in ["n", "later", "tick", "feed", "missing"] {
            let at = Span::point(9, 4);
            let p = PropertyDecl {
                name: "probe".into(),
                span: at,
                kind: PropertyKind::Always,
                lines: vec![
                    PropertyLine {
                        span: at,
                        form: PropertyForm::Hold {
                            name: name.into(),
                            test: PropertyTest::Whole,
                        },
                    },
                    PropertyLine {
                        span: at,
                        form: PropertyForm::OnlyWrites(vec![name.into()]),
                    },
                ],
            };
            let d = property_doc(&f, &e, std::slice::from_ref(&p));
            emit(11, &d, ca::check_properties(&e.root, &f.fns, &[p]));
        }
    }
    for chord in ["Insert","Meta+Insert","Alt+Insert","PageUp","Control+Plus","Control++","",
        "",
        "Shift+",
        "++",
        "Meta++",
        "Alt+Shift+Plus",
        "Shift+Control+J",
        "Space",
        "Enter",
        "Tab",
        "PageUp","PageDown","PageUP","NumpadDivide","NumpadAdd","Home","End","F35","F34",
        "ArrowDown",
        "F1",
        "F035",
        "F36",
        "F256",
        "F00",
        "Ç",
        "Unknown+a",
        "a\0b+C",
        "Meta+Shift+*",
    ]
    .into_iter()
    .map(String::from)
    .chain((32u8..=126).flat_map(|c| [format!("{}", c as char), format!("Shift+{}", c as char)]))
    {
        chord_case(&chord);
    }
    for src in [
        "component App\n  state flag = true\n  view\n    button \"go\" aria-keyshortcuts=(flag ? \"Meta+j\" : \"Alt+Tab\")\n",
        "component App\n  view\n    text \"none\"\n",
        "component App\n  view\n    button \"go\" aria-keyshortcuts=\"Meta+j Alt+Tab Control+Escape Control+Alt+Delete Meta++\" action=\"fire\"\n",
        "component App\n  view\n    button \"go\" aria-keyshortcuts=\"Meta+Escape Meta+Shift+Escape Alt+F4 Alt+Space Control+j Control+j Shift+* Meta+j Control+8\"\n",
        "component App\n  view\n    Widget(keys=\"Meta+J\")\ncomponent Widget\n  props\n    keys: string\n  view\n    button \"go\" aria-keyshortcuts=keys\n",
    ]{
        use std::collections::BTreeMap;
        let f=contract_syntax::parse(src).unwrap();
        let m=BTreeMap::from([("Game".into(),BTreeMap::from([("KeyJ".into(),vec!["fire".into(),"move".into()]),("NumpadAdd".into(),vec!["add".into()]),("Digit8".into(),vec!["go".into()]),("Numpad8".into(),vec!["eight".into()])]))]);
        println!("14:{}:{:02x}",hex(&Doc::file(&f).data),ca::declares_shortcuts(&f) as u8);
        emit(15,&Doc::file(&f),ca::check_windows_shortcuts(&f));
        emit(16,&Doc::world(&f,&m),ca::check_shortcut_keys(&f,&m))
    }
    for hit in ["hit", "hit(1)", "hit(1,2)"] {
        let src=format!("component App\n  state n = 1\n  action hit(x: number, y: number)\n    n = x + y\n  provide\n    zed = {hit}\n    alpha = {hit}\n  view\n    Wrap()\ncomponent Wrap\n  view\n    Child()\ncomponent Child\n  inject\n    zed: action\n    alpha: action\n  view\n    button \"run\" press=zed\n    button \"go\" press=alpha\n");
        let f = contract_syntax::parse(&src).unwrap();
        let ck = contract_types::check(&f, |_| false).unwrap();
        emit(
            7,
            &Doc::checked(&ck),
            ca::check_all(&ck).err().unwrap_or_default(),
        )
    }
    {
        let mut src = "component App\n  state n = 1\n  derive d0 = n\n".to_string();
        for i in 0..12 {
            src.push_str(&format!("  derive d{} = d{i} + d{i}\n", i + 1))
        }
        src.push_str(
            "  action stale\n    n = 2\n    n = d12\n  view\n    button \"run\" press=stale\n",
        );
        let f = contract_syntax::parse(&src).unwrap();
        let ck = contract_types::check(&f, |_| false).unwrap();
        emit(
            3,
            &Doc::expanded(&f, &ck.expanded),
            ca::read_after_assign(&ck),
        )
    }
    for s in feeds() {
        let f = contract_syntax::parse(&s).unwrap();
        let checked = contract_types::check(&f, |_| false).unwrap();
        footprints::table(&f, &checked.expanded);
        emit(
            7,
            &Doc::checked(&checked),
            ca::check_all(&checked).err().unwrap_or_default(),
        )
    }
    regressions::cases();
    wrappers::members();
    wrappers::scenarios();
    round4::shown();
    round4::sets();
    round4::scope();
    round5::cases();
    suggestions::module_commands();
    round5::cycles();
}
fn feeds() -> Vec<String> {
    let capture = "some(page + step)";
    let action = "action advance\n    more feed";
    [(capture,action),("some(feed.length)",action),
        ("some(size)","derive size = feed.length"),
        ("some(tick)","derive tick = performanceNow()"),
        (capture,"task load key=hasMore(feed):\n    change(increase)\n  action increase\n    step = step + 1"),
        (capture,"task tick when performanceNow() > 1:\n    every(100, advance)\n  action advance\n    more feed")
    ].map(|(next,extra)|format!("component App:
  state step = 1
  resource feed = fetch(cursor)
    pages cursor: number
    next (page, prev) => {next}
    limit 4
    as shape number
  {extra}
  view:
    text \"ok\"
")).into()
}

fn chord_case(chord:&str) {
    let (mods, codes) = ca::chord_codes(chord);
    let mut bytes = u32::try_from(mods.len()).unwrap().to_le_bytes().to_vec();
    for m in mods {
        let a = u32::try_from(m.as_ptr() as usize - chord.as_ptr() as usize).unwrap();
        bytes.extend(a.to_le_bytes());
        bytes.extend((a.checked_add(u32::try_from(m.len()).unwrap()).unwrap()).to_le_bytes())
    }
    for code in codes {
        bytes.extend(code.as_bytes());
        bytes.push(0)
    }
    println!("13:{}:{}", hex(&Doc::chord(chord).data), hex(&bytes))
}

pub use contract::{forma_levels as level_api, forma_params};
use contract::{forma_levels::Designs, forma_params::params_of};
use serde_json::json;
use std::io::Write;
mod code;
mod extra;
mod spans;
mod loans;
use loans::Packet;
fn collect(dir: &std::path::Path) {
    let app = params_of(&dir.join("app.contract"));
    let text = std::fs::read_to_string(dir.join("app.forma")).unwrap();
    let vocab = contract_lower::forma_vocab();
    let d = Designs::read("app.forma", Some(&text), &app, &vocab);
    assert!(!app.failed && !app.tokens.is_empty());
    emit(&d);
    if std::thread::current()
        .name()
        .unwrap()
        .ends_with("a_base_a_role_and_an_expression")
    {
        spans::capture(dir);
        extra::capture(&app);
        code::capture();
        let mut app = app.clone();
        app.identities.push("second.contract#Map".into());
        app.packages.insert(0, app.packages[0].clone());
        app.packages[0].text = "forma empty\n\ntheme\n  empty = #ffffff\n".into();
        app.packages[1].package = None;
        app.tokens[0].param.default = " \u{00a0}radius.md\n".into();
        app.tokens[1].param.default = "radius.full".into();
        let mut d = Designs::read(
            "a\u{8}\t\n\u{c}\r\u{0}\u{1f}\\\"🦊",
            Some(
                "forma t\n\ntheme\n  ink = #111111\n\nparams\n  Map.pin = #111111\n  Card.inset = radius.lg\n",
            ),
            &app,
            &vocab,
        );
        d.roles = vec![
            "-exact-".into(),
            "-exact--exact-".into(),
            "AccentColor".into(),
        ];
        emit(&d);
        app.tokens[1].param.default = "secondary-label".into();
        app.tokens[2].param.default = "AccentColor".into();
        app.tokens[3].param.default = "not valid".into();
        let mut d = Designs::read(
            "app",
            Some("forma t\n\ntheme\n  accentcolor = #111111\n\nparams\n  Card.other = space.md\n"),
            &app,
            &vocab,
        );
        d.roles = vec![
            "-exact--exact-".into(),
            "-exact-secondary-label".into(),
            "AccentColor".into(),
        ];
        let mut line = d.app.as_ref().unwrap().tokens[0].clone();
        line.name.value = "not valid".into();
        d.app.as_mut().unwrap().tokens.push(line);
        emit(&d);
    }
}
fn emit(d: &Designs<'_>) {
    let app = d.app_params;
    let b = Packet::pack(d);
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("designs.tsv")
        .unwrap();
    let tuples = d
        .app
        .as_ref()
        .unwrap()
        .axes
        .iter()
        .map(|a| a.values.len())
        .product::<usize>();
    let answers: Vec<_> = app
        .tokens
        .iter()
        .map(|p| {
            let mut out = json!({"tuples":vec![json!({});tuples]});
            d.annotate(p, &mut out);
            json!([
                out,
                d.reaches(p),
                d.set(p).map(|t| t.name.line),
                d.reference(&p.param.default)
            ])
        })
        .collect();
    let queries: Vec<_> = [
        "",
        "-exact-",
        "AccentColor",
        "accentcolor",
        "secondary-label",
        "missing",
    ]
    .iter()
    .map(|s| {
        d.role(s)
            .map(|r| d.roles.iter().position(|v| v == r).unwrap())
    })
    .collect();
    let hex: String = b.0.iter().map(|c| format!("{c:02x}")).collect();
    writeln!(
        f,
        "{}\t{}\t{}\t{}",
        std::thread::current().name().unwrap(),
        hex,
        json!(answers),
        json!(queries)
    )
    .unwrap();
}
mod forma_levels;
mod forma_serve;

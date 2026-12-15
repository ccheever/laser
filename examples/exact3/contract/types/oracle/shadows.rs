use contract_syntax::{parse, File, Span};
use contract_types::Shapes;
use exact_plan::Stdlib;
include!(env!("CT_SHADOWS"));
#[path = "adapter/shadow_wire.rs"]
mod wire;
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>())
}
fn observe(file: &File, s: &mut Shapes) {
    let rows = wire::entries(s, Some(file));
    let (text, pool) = wire::pack(&rows);
    let old = s.shadows.len();
    let frozen: Vec<_> = rows
        .iter()
        .map(|(c, n, k, t)| (c.to_string(), n.to_string(), *k, *t))
        .collect();
    shadows::declare(file, s);
    let order: Vec<_> = s
        .shadows
        .iter()
        .map(|((c, n), (k, t))| {
            frozen
                .iter()
                .position(|q| q == &(c.clone(), n.clone(), *k, *t))
                .unwrap() as u32
        })
        .collect();
    println!(
        "declare\t{}\t{}\t{old}\t{}!",
        hex(&text),
        words(&pool),
        words(&order)
    );
}
fn query(s: &Shapes, name: &str, c: Option<&str>) {
    let (data, rows) = wire::pack(&wire::entries(s, None));
    let answer = shadows::note(name, c, s);
    println!(
        "note\t{}\t{}\t{}\t{}\t{}\t{}!",
        hex(&data),
        words(&rows),
        hex(name.as_bytes()),
        hex(c.unwrap_or("").as_bytes()),
        c.is_some() as u32,
        hex(answer.as_bytes())
    );
}
fn main() {
    let src="fn sum(x: number) -> number = x\ncomponent App\n  state v = 0\n  action sortBy(key)\n    v = key\n  view\n    text \"ok\"\n";
    let mut file = parse(src).unwrap();
    let original = file.components[0].actions[0].clone();
    let mut s = Shapes::default();
    observe(&file, &mut s);
    observe(&file, &mut s);
    for c in [None, Some("App"), Some("Child"), Some("")] {
        for name in [
            "sum", "sortBy", "sortBy#2", "sum#2", "map", "sortBy#", "", "#1",
        ] {
            query(&s, name, c);
        }
    }
    s.shadows.insert(
        ("Child".into(), "sortBy".into()),
        ("action", Span::point(u32::MAX, 4)),
    );
    s.shadows
        .insert(("β".into(), "á".into()), ("other", Span::point(0, 2)));
    for c in [None, Some("App"), Some("Child"), Some("β")] {
        for name in ["sortBy", "sortBy#1", "á", "á#1"] {
            query(&s, name, c);
        }
    }
    for fun in Stdlib::ALL {
        let name = fun.name();
        let mut a = original.clone();
        a.name = name.into();
        let mut b = a.clone();
        b.span = Span::point(500, 5);
        let mut bad = a.clone();
        bad.name.push('_');
        file.components[0].actions = vec![bad, a, b];
        observe(&file, &mut Shapes::default());
    }
    for name in ["", "SortBy", "λ", "sort", "sortBy#1"] {
        file.fns.clear();
        file.components[0].actions[0].name = name.into();
        file.components[0].actions.truncate(1);
        observe(&file, &mut Shapes::default());
    }
    file.components.clear();
    observe(&file, &mut Shapes::default());
    query(&Shapes::default(), "sum", None);
}

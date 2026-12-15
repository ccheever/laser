// Each entry gets its own repeatable stream, including successes, partial
// declarations, and malformed combinations of otherwise valid clauses.
use std::io::Write;

fn sample(entry: &str, i: u32, seed: u32) -> String {
    let pick = |items: &[&'static str]| items[seed as usize % items.len()];
    let name = format!("n{i:x}");
    let expr = match (seed >> 8) % 8 {
        0 => name.clone(),
        1 => format!("f({name},g(2))"),
        2 => format!("({name} + 1)"),
        3 => format!("{name}.field"),
        4 => format!("\"é{name}\""),
        5 => format!("[{name}, true]"),
        6 => format!("{name}("),
        _ => format!("{name} +"),
    };
    let ty = match (seed >> 16) % 9 {
        0 => format!("option<Id<{name}, number>[]>"),
        1 => format!("action(arg: {name}, number?)"),
        2 => format!("enum<\"é\",\"{name}\">"),
        3 => format!("list<{name}>"),
        4 => format!(
            "{name}[{}]",
            pick(&["0", "1", "1.0", "4294967295", "4294967296", "00001", ""])
        ),
        5 => format!(
            "{name}{}",
            "[]".repeat(if i % 1024 == 0 { 127 + (seed % 3) as usize } else { 2 })
        ),
        6 => format!("option<{name}"),
        7 => format!("{name}??"),
        _ => name.clone(),
    };
    let gate = pick(&["mount", "when ok key=id", "when ok", "key=k", "key", "", "mount when"]);
    let mut s = match entry {
        "type_expr" => ty,
        "params_section" => format!(
            "params:\n  {name}: {} = \"red\" {}",
            pick(&["color", "box-shadow", "size", "float", ""]),
            if seed & 128 == 0 { "step=1" } else { "help=1 help=2" }
        ),
        "mutation" => format!(
            "mutation {name} {} as shape {ty}",
            pick(&["", "queue", "parallel", "queue parallel", "\n  queue", "then save"])
        ),
        "resource" => format!(
            "resource {name} = fetch({expr}) {}",
            pick(&[
                "",
                "keep",
                "with a when ok",
                "for i in xs key=i.id",
                "pages c: string next p => p.next limit 4294967296",
                "else empty() keep",
                "\n  when ok\n  keep"
            ])
        ),
        "task" => format!(
            "task {name} {gate}:\n  {}",
            if seed & 128 == 0 {
                "every(frame, fire)"
            } else {
                "after(1, done)"
            }
        ),
        "sequence" => format!("sequence {name} {gate}:\n  play({expr}, ended=done)"),
        "source_decl" => format!(
            "source {name}(x: {ty}) {}:\n  url \"/é\"\n  max-pages 008",
            pick(&["-> T", "as remote X3RS", "as shape T", "as remote bad", ""])
        ),
        "routes_decl" if seed & 8 != 0 => format!(
            "routes App:\n  redirect \"/{name}\" -> home status={}",
            pick(&[
                "0",
                "0.5",
                "-3",
                "1",
                "4294967294",
                "4294967295",
                "4294967296",
                "5000000000",
                "1e300"
            ])
        ),
        "routes_decl" => format!(
            "routes {name}:\n  home \"/:{name}: int\" {}\n    child \"/é\"",
            pick(&[
                "",
                "?flag: bool = true",
                "?v=-0.25",
                "modal fullscreen",
                "Page",
                "\n    when ok else redirect child"
            ])
        ),
        "property_decl" => format!(
            "{} \"{name}\":\n  expect state {name} {}",
            pick(&["always", "after clock", "after \"run\""]),
            if seed & 128 == 0 {
                "== old + 1"
            } else {
                "in true false -1"
            }
        ),
        "requires_clause" => format!("requires {expr}"),
        "action_body" => format!(":\n  requires {expr}\n  {name} = 1"),
        "tool" => format!(
            "tool {name} {} \"é\" = update returns {expr}",
            pick(&[
                "reads",
                "writes additive",
                "destroys",
                "unknown",
                "writes closed closed"
            ])
        ),
        "collection" => format!(
            "collection {name}: X key {} {}{}",
            pick(&["id", "(a,b)", "(a,a)", "(a)", ""]),
            if seed & 128 == 0 { "origin" } else { "from get()" },
            if seed & 256 == 0 { "" } else { ":\n  order (id desc)" }
        ),
        "collection_write" => format!(
            "write {name}.{}({expr})",
            pick(&["add", "put", "set", "remove", "del", ""])
        ),
        "at_write" => format!("write {name}{}", pick(&[".add(x)", " = y.set(z)", " x", "", ":"])),
        "implicit_collection_key" => format!(
            "{name}\ncollection {name}: X key {} origin",
            pick(&["id", "(a,b)", "(a)", ""])
        ),
        "view_write_error" => format!(
            "{name}.{}(item)\ncollection {name}: X key id origin",
            pick(&["add", "put", "set", "remove", "other"])
        ),
        "clause_ahead" => format!(
            "{} {name}",
            pick(&[
                "queue",
                "prefix\n  queue",
                "prefix\nqueue",
                "prefix\n  other",
                "parallel",
                ""
            ])
        ),
        "component" | "members_block" => {
            let keyword = if entry == "component" { "component" } else { "members" };
            format!(
                "{keyword} {name}:\n  {}\n  state {name}: {ty} = {expr}",
                pick(&[
                    "slot",
                    "derive a = 1",
                    "mutation b queue",
                    "props:\n    x: string",
                    "provide:\n    a",
                    "inject:\n    a: number",
                    "/- state x = 1",
                    "slot\n  slot"
                ])
            )
        }
        _ => panic!("{entry}"),
    };
    if seed % 19 == 1 && !matches!(entry, "implicit_collection_key" | "view_write_error") {
        let mut cut = (seed as usize >> 5) % (s.len() + 1);
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        // The outer dispatch promises a property keyword. Probe violations
        // separately in child processes because the Rust build aborts.
        if entry == "property_decl" {
            cut = cut.max(s.find(' ').unwrap());
        }
        s.truncate(cut);
        if !s.contains(&name) {
            s.push('\n');
            s.push_str(&name);
        }
    }
    if i % 257 == 9 {
        s.push(char::from((i % 32) as u8));
    }
    if seed & 16 != 0 {
        s.push('\n');
    }
    if seed & 32 != 0 {
        s = s.replace('\n', "\r\n");
    }
    s
}
fn main() {
    if let Some(side) = std::env::var_os("CS_DECL_PANIC") {
        let observe = if side == "rust" {
            cs_capture::parser::observe
        } else {
            adapted::parser::observe
        };
        let _ = observe("property_decl", &std::env::args().nth(1).unwrap(), 0);
        return;
    }
    adapted::parser::verify_wire_lengths();
    let count: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let fallback = std::env::var("CS_DECL_FALLBACK").ok();
    let skip = std::env::var("CS_DECL_SKIP").ok();
    for entry in std::fs::read_to_string("entries").unwrap().lines() {
        if skip.as_deref().or(fallback.as_deref()).is_some_and(|s| s != entry) {
            continue;
        }
        let mut seed = 0x5ca1_0037u32;
        for i in 0..count {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let src = sample(entry, i, seed);
            let expected = cs_capture::parser::observe(entry, &src, seed);
            let before = adapted::parser::visits(entry);
            let actual = if fallback.is_some() {
                expected.clone()
            } else {
                adapted::parser::observe(entry, &src, seed)
            };
            if adapted::parser::visits(entry) == before && skip.is_none() {
                eprintln!("No K call {entry} {i} {src:?}");
                std::process::exit(43);
            }
            if actual != expected {
                eprintln!("Mismatch {entry} {i} {seed} {src:?}\nRust {expected}\nAdapter {actual}");
                std::process::exit(42);
            }
        }
        println!("Matched {entry} {count}");
        std::io::stdout().flush().unwrap();
    }
}

// Grammar and random edit distributions from the 03cc742837 independent review.
fn pk<'a>(r: &mut Rng, v: &[&'a str]) -> &'a str { v[r.n(v.len())] }
fn ch(r: &mut Rng, n: usize) -> bool { r.n(n) == 0 }
type Fl = Vec<(String, String)>;
fn kv(k: &str, v: impl Into<String>) -> (String, String) { (k.to_string(), v.into()) }
const JUNK: &[&str] = &["1","-1","0","1.5","true","false","'s'","\"\"","[]","[1]","['a']","{}","{a=1}","1979-05-27","1979-05-27T07:32:00Z","nan","inf","-inf","4294967295","4294967296","-9223372036854775808","9223372036854775807","9223372036854775808","0x10","0o7","0b1","1_000","1e3","'''x'''","\"\\u00e9\"","\"\\t\"","+1","-0","-0.0","1e400","[[]]","[1,'a']","{kind='int'}","07","1.","'a\tb'","07:32:00","[{}]","{kind='list'}"];
const NAMES: &[&str] = &["a","core","scan","Row","Mode","x1","default","media.camera","a-b","A","","é","s","op","v","9z","a_b"];
const TARGETS: &[&str] = &["ios","macos","tvos","android","web","linux","windows"];
thread_local! { static RATE: std::cell::Cell<usize> = const { std::cell::Cell::new(40) }; }
fn mutate(r: &mut Rng, f: &mut Fl) {
    if !ch(r, RATE.get()) || f.is_empty() { return; }
    let i = r.n(f.len());
    match r.n(7) {
        0 => { f.remove(i); }
        1 => { let x = f[i].clone(); f.push(x); }
        2 => f[i].1 = pk(r, JUNK).to_string(),
        3 => f.push(kv(pk(r, &["extra","Kind","type","name_","x-y","\"q k\"","a.b","kind"]), pk(r, JUNK))),
        4 => f[i].1 = format!("'{}'", pk(r, &["Int","integer","first_party","app-local ","","IOS","ios","pool","main","lossless","once","boot","busy","queue","share","eq","unit","attended"])),
        5 => f[i].0 = f[i].0.replace('_', "-"),
        _ => { let j = r.n(f.len()); f.swap(i, j); }
    }
}
fn inl(r: &mut Rng, mut f: Fl) -> String {
    mutate(r, &mut f);
    let body = f.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", ");
    if body.is_empty() { "{}".into() } else { format!("{{ {body} }}") }
}
fn arr(v: Vec<String>) -> String { format!("[{}]", v.join(", ")) }
fn ts(r: &mut Rng, pool: &[&str]) -> String { let v = pk(r, pool); match r.n(10) { 0 => format!("\"{v}\""), 1 => format!("'''{v}'''"), 2 => format!("\"\"\"{v}\"\"\""), _ => format!("'{v}'") } }
fn tl(r: &mut Rng, pool: &[&str]) -> String { let n = r.n(3); arr((0..n).map(|_| ts(r, pool)).collect()) }
fn tb(r: &mut Rng) -> String { pk(r, &["true", "false"]).into() }
fn ti(r: &mut Rng) -> String { pk(r, &["0","1","-1","42","-9223372036854775808","9223372036854775807","1_000","0x1F","+7","0o17","0b101","-0"]).into() }
fn tf(r: &mut Rng) -> String { pk(r, &["0.0","1.5","-2.5e3","1e10","inf","-inf","3","-0.0","5e-324","1.7976931348623157e308","0.1","1_0.5","+1.0","6.02E23","9007199254740993","0.30000000000000004","1e-7","123456789012345680000.0"]).into() }
fn tu(r: &mut Rng) -> String { pk(r, &["0","1","16","4294967295","4294967296","-1","65536","1_0","0x10"]).into() }
fn ttype(r: &mut Rng, depth: usize) -> String {
    let mut f: Fl = vec![];
    let kind = match if depth > 3 { r.n(6) } else { r.n(12) } {
        0 => "unit", 1 => "bool",
        2 => { if ch(r, 2) { f.push(kv("min", ti(r))); } if ch(r, 2) { f.push(kv("max", ti(r))); } "int" }
        3 => { if ch(r, 2) { f.push(kv("min", tf(r))); } if ch(r, 2) { f.push(kv("max", tf(r))); } "float" }
        4 => { if ch(r, 2) { f.push(kv("max_bytes", tu(r))); } "string" }
        5 => { if ch(r, 2) { f.push(kv("max_bytes", tu(r))); } "bytes" }
        6 | 10 => { f.push(kv("inner", ttype(r, depth + 1))); "option" }
        7 | 11 => { f.push(kv("item", ttype(r, depth + 1))); if ch(r, 2) { f.push(kv("max_len", tu(r))); } "list" }
        8 => { f.push(kv("handle_kind", ts(r, NAMES))); if ch(r, 2) { f.push(kv("borrowed", tb(r))); } "handle" }
        _ => { f.push(kv("name", ts(r, NAMES))); "named" }
    };
    let at = r.n(f.len() + 1);
    f.insert(at, kv("kind", format!("'{kind}'")));
    inl(r, f)
}
fn tfield(r: &mut Rng) -> String {
    let mut f = vec![kv("name", ts(r, NAMES)), kv("type", ttype(r, 0))];
    if ch(r, 3) { f.push(kv("optional", tb(r))); } if ch(r, 4) { f.push(kv("doc", ts(r, NAMES))); }
    inl(r, f)
}
fn tfields(r: &mut Rng) -> String { let n = r.n(3); arr((0..n).map(|_| tfield(r)).collect()) }
fn tgrant(r: &mut Rng) -> String {
    let f = match r.n(3) { 0 => vec![kv("kind", "'capability'"), kv("name", ts(r, NAMES))],
        1 => vec![kv("kind", "'path-prefix'"), kv("capability", ts(r, NAMES)), kv("arg", ts(r, NAMES))],
        _ => vec![kv("kind", "'url-origin'"), kv("capability", ts(r, NAMES)), kv("arg", ts(r, NAMES))] };
    inl(r, f)
}
fn tgrants(r: &mut Rng) -> String { let n = r.n(3); arr((0..n).map(|_| tgrant(r)).collect()) }
fn tcontrib(r: &mut Rng) -> String {
    let s = |r: &mut Rng| ts(r, NAMES);
    let f = match r.n(14) {
        0 => vec![kv("kind", "'entitlement'"), kv("key", s(r)), kv("value", s(r)), kv("privileged", tb(r))],
        1 => vec![kv("kind", "'info-plist'"), kv("key", s(r)), kv("value", s(r))],
        2 => vec![kv("kind", "'privacy-manifest'"), kv("category", s(r)), kv("reasons", tl(r, NAMES))],
        3 => vec![kv("kind", "'xcframework'"), kv("name", s(r)), kv("dynamic", tb(r))],
        4 => vec![kv("kind", "'swift-pm'"), kv("package", s(r)), kv("product", s(r)), kv("revision", s(r))],
        5 => vec![kv("kind", "'android-permission'"), kv("name", s(r))],
        6 => vec![kv("kind", "'android-foreground-service'"), kv("service_type", s(r))],
        7 => vec![kv("kind", "'android-maven-repo'"), kv("url", s(r))],
        8 => vec![kv("kind", "'app-group'"), kv("group_id", s(r))],
        9 => vec![kv("kind", "'cooperative-delegate'"), kv("protocol", s(r))],
        10 => vec![kv("kind", "'os-extension'"), kv("extension_kind", s(r)), kv("target_name", s(r))],
        11 => vec![kv("kind", "'app-intents-metadata'"), kv("module_name", s(r))],
        12 => vec![kv("kind", "'adapter-sources'"), kv("target", ts(r, TARGETS)), kv("paths", tl(r, NAMES))],
        _ => vec![kv("kind", "'android-manifest-fragment'"), kv("path", s(r)), kv("xml", s(r))],
    };
    inl(r, f)
}
fn tcontribs(r: &mut Rng) -> String { let n = r.n(3); arr((0..n).map(|_| tcontrib(r)).collect()) }
fn rec(r: &mut Rng, f: Fl) -> Fl { let mut f = f; mutate(r, &mut f); f }
fn tslice(r: &mut Rng) -> Fl {
    let mut f = vec![kv("name", ts(r, NAMES))];
    if ch(r, 2) { f.push(kv("link_unit", ts(r, NAMES))); } if ch(r, 4) { f.push(kv("shared_rust_core", ts(r, NAMES))); }
    if ch(r, 4) { f.push(kv("host_services", tl(r, NAMES))); } if ch(r, 3) { f.push(kv("grants", tgrants(r))); }
    if ch(r, 2) { f.push(kv("contributions", tcontribs(r))); } if ch(r, 4) { f.push(kv("required_config_keys", tl(r, NAMES))); }
    if ch(r, 5) { f.push(kv("doc", ts(r, NAMES))); }
    rec(r, f)
}
fn tsupport(r: &mut Rng) -> String {
    let mut f = vec![kv("target", ts(r, TARGETS)), kv("supported", tb(r))];
    if ch(r, 3) { f.push(kv("min_os", ts(r, &["17.0", "1"]))); } if ch(r, 3) { f.push(kv("refusal_reason", ts(r, NAMES))); }
    if ch(r, 3) { f.push(kv("binding", ts(r, NAMES))); }
    if ch(r, 3) { let p = vec![kv("field", ts(r, NAMES)), kv("allowed_values", tl(r, NAMES))]; let p = inl(r, p); f.push(kv("predicates", arr(vec![p]))); }
    if ch(r, 3) { f.push(kv("receipt_class", ts(r, &["unattended", "attended", "peripheral-rig"]))); }
    inl(r, f)
}
fn tprovider(r: &mut Rng) -> Fl {
    let n = r.n(3);
    let mut f = vec![kv("name", ts(r, NAMES)), kv("targets", arr((0..n).map(|_| tsupport(r)).collect()))];
    if ch(r, 3) { f.push(kv("default_for_targets", tl(r, TARGETS))); } if ch(r, 3) { f.push(kv("contributions", tcontribs(r))); }
    if ch(r, 4) { f.push(kv("required_config_keys", tl(r, NAMES))); }
    rec(r, f)
}
fn top(r: &mut Rng) -> Fl {
    let mut f = vec![kv("name", ts(r, NAMES)), kv("slice", ts(r, NAMES)), kv("affinity", ts(r, &["main", "pool"])), kv("result", ttype(r, 0))];
    if ch(r, 3) { f.push(kv("sync_from_owner", tb(r))); } if ch(r, 2) { f.push(kv("args", tfields(r))); }
    if ch(r, 4) { f.push(kv("errors", tl(r, NAMES))); }
    if ch(r, 3) { let k = vec![kv("package_id", ts(r, NAMES)), kv("resource_name", ts(r, NAMES))]; let k = inl(r, k); f.push(kv("resources", arr(vec![k]))); }
    if ch(r, 4) { f.push(kv("coordinators", tl(r, NAMES))); } if ch(r, 3) { f.push(kv("contention", ts(r, &["queue", "busy"]))); }
    if ch(r, 4) { f.push(kv("retain_lease_across_callbacks", tb(r))); }
    if ch(r, 3) { let mut c = vec![kv("name", ts(r, NAMES)), kv("args", tfields(r)), kv("result", ttype(r, 1)), kv("budget_ms", tu(r))];
        if ch(r, 2) { c.push(kv("allowed_reentrant_ops", tl(r, NAMES))); } let c = inl(r, c); f.push(kv("callbacks", arr(vec![c]))); }
    if ch(r, 4) { f.push(kv("durable", ts(r, &["idempotent", "unknown"]))); } if ch(r, 4) { f.push(kv("grants", tgrants(r))); }
    if ch(r, 4) { f.push(kv("requires_user_activation", tb(r))); } if ch(r, 4) { f.push(kv("requires_foreground", tb(r))); }
    if ch(r, 5) { f.push(kv("doc", ts(r, NAMES))); }
    rec(r, f)
}
fn tstream(r: &mut Rng) -> Fl {
    let c = match r.n(4) { 0 => vec![kv("kind", "'latest-value'")], 1 => vec![kv("kind", "'latest-value'"), kv("window_ms", tu(r))],
        2 => vec![kv("kind", "'lossless'"), kv("capacity", tu(r))], _ => vec![kv("kind", "'loss-tolerant'"), kv("capacity", tu(r))] };
    let mut f = vec![kv("name", ts(r, NAMES)), kv("slice", ts(r, NAMES)), kv("item", ttype(r, 0)), kv("contract", inl(r, c))];
    if ch(r, 4) { f.push(kv("grants", tgrants(r))); } if ch(r, 5) { f.push(kv("doc", ts(r, NAMES))); }
    rec(r, f)
}
fn tview(r: &mut Rng) -> Fl {
    let mut f = vec![kv("name", ts(r, NAMES)), kv("slice", ts(r, NAMES))];
    if ch(r, 2) { f.push(kv("props", tfields(r))); }
    if ch(r, 2) { let mut c = vec![kv("name", ts(r, NAMES)), kv("replay", ts(r, &["once", "replay-safe", "coalesce-latest"]))];
        if ch(r, 2) { c.push(kv("args", tfields(r))); } let c = inl(r, c); f.push(kv("commands", arr(vec![c]))); }
    if ch(r, 2) { let e = vec![kv("name", ts(r, NAMES)), kv("payload", ttype(r, 1))]; let e = inl(r, e); f.push(kv("events", arr(vec![e]))); }
    if ch(r, 4) { f.push(kv("grants", tgrants(r))); }
    rec(r, f)
}
fn tterm(r: &mut Rng) -> String {
    let f = match r.n(5) { 0 => vec![kv("kind", "'request-field'"), kv("field", ts(r, NAMES))], 1 => vec![kv("kind", "'reply-field'"), kv("field", ts(r, NAMES))],
        2 => vec![kv("kind", "'int-lit'"), kv("value", ti(r))], 3 => vec![kv("kind", "'str-lit'"), kv("value", ts(r, NAMES))], _ => vec![kv("kind", "'bool-lit'"), kv("value", tb(r))] };
    inl(r, f)
}
fn module_toml(r: &mut Rng) -> String {
    let mut scalars: Fl = vec![kv("package_id", ts(r, &["local/demo", "@exact/media", "acme/demo", "local/a-b", ""])), kv("kind", ts(r, &["first-party", "app-local"]))];
    if ch(r, 2) { scalars.push(kv("version", ts(r, &["1", "0.2.0"]))); } if ch(r, 3) { scalars.push(kv("doc", ts(r, &["d", "雪", "a\\nb", "line"]))); }
    if ch(r, 3) { scalars.push(kv("allowed_profiles", tl(r, &["direct", "app-store", "play", "enterprise", "app-drop", "microsoft-store", "flatpak"]))); }
    let mut secs: Vec<(&str, Vec<Fl>)> = vec![];
    let n = r.n(3); secs.push(("slices", (0..n).map(|_| tslice(r)).collect()));
    let n = r.n(3); secs.push(("providers", (0..n).map(|_| tprovider(r)).collect()));
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("coordinators", (0..n).map(|_| { let f = vec![kv("name", ts(r, NAMES)), kv("policy", ts(r, &["share", "exclusive-lease", "refuse-second"]))]; rec(r, f) }).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("shapes", (0..n).map(|_| { let f = vec![kv("name", ts(r, NAMES)), kv("fields", tfields(r))]; rec(r, f) }).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("enums", (0..n).map(|_| { let f = vec![kv("name", ts(r, NAMES)), kv("members", tl(r, NAMES))]; rec(r, f) }).collect())); }
    if ch(r, 2) { let n = 1 + r.n(2); secs.push(("operations", (0..n).map(|_| top(r)).collect())); }
    if ch(r, 2) { let n = 1 + r.n(2); secs.push(("published_values", (0..n).map(|_| { let mut f = vec![kv("name", ts(r, NAMES)), kv("slice", ts(r, NAMES)), kv("type", ttype(r, 0))]; if ch(r, 4) { f.push(kv("doc", ts(r, NAMES))); } rec(r, f) }).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("streams", (0..n).map(|_| tstream(r)).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("views", (0..n).map(|_| tview(r)).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("activation_roots", (0..n).map(|_| { let mut f = vec![kv("id", ts(r, NAMES)), kv("slice", ts(r, NAMES)), kv("kind", ts(r, &["boot", "delegate-hook", "background-wake"]))];
        if ch(r, 2) { f.push(kv("prewarm_safe", tb(r))); } if ch(r, 2) { f.push(kv("delegate_hook", ts(r, NAMES))); } rec(r, f) }).collect())); }
    if ch(r, 3) { let n = 1 + r.n(2); secs.push(("response_predicates", (0..n).map(|_| { let mut f = vec![kv("name", ts(r, NAMES)), kv("operation", ts(r, NAMES)), kv("lhs", tterm(r)), kv("op", ts(r, &["eq", "ne", "lt", "le", "gt", "ge"])), kv("rhs", tterm(r))];
        if ch(r, 2) { f.push(kv("admission", tb(r))); } rec(r, f) }).collect())); }
    mutate(r, &mut scalars);
    let nl = pk(r, &["\n", "\n", "\n", "\r\n", "\n\n"]);
    let mut out = String::new();
    if ch(r, 30) { out.push_str(pk(r, &["# header\n", "\u{feff}", "\n\n", " \t\n"])); }
    let tables = ch(r, 2);
    for (k, v) in &scalars { out.push_str(&format!("{k} = {v}{nl}")); }
    if !tables {
        for (k, rows) in &secs {
            let body = rows.iter().map(|f| { let b = f.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", "); format!("{{ {b} }}") }).collect::<Vec<_>>();
            out.push_str(&format!("{k} = [{}]{nl}", body.join(if ch(r, 4) { ",\n  " } else { ", " })));
        }
    } else {
        for (k, rows) in &secs {
            if rows.is_empty() { if ch(r, 2) { out = format!("{k} = []{nl}{out}"); } continue; }
            for f in rows { out.push_str(&format!("[[{k}]]{nl}")); for (a, b) in f { out.push_str(&format!("{a} = {b}{nl}")); } }
        }
    }
    out
}
fn bytemut(r: &mut Rng, s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    if c.is_empty() { return String::new(); }
    let i = r.n(c.len());
    match r.n(5) {
        0 => { c.remove(i); }
        1 => c.insert(i, ['"', '\'', '[', ']', '{', '}', '=', ',', '\n', '#', '.', '\r', '\t', '\u{7f}', '\0', 'é', '\\', '-', '+', '_', ' ', ':', '<', '>', '?', '(', ')'][r.n(27)]),
        2 => c.truncate(i),
        3 => { let j = r.n(c.len()); c.swap(i, j); }
        _ => { let x = c[i]; c.insert(i, x); }
    }
    c.into_iter().collect()
}
fn cty(r: &mut Rng, d: usize) -> String {
    let base = pk(r, &["int", "bool", "boolean", "string", "bytes", "number", "Row", "Item", "unit", "float", "x"]).to_string();
    let mut t = if d < 3 && ch(r, 4) { format!("option<{}>", cty(r, d + 1)) } else { base };
    for _ in 0..r.n(3) { t.push_str(pk(r, &["[]", "?", "[4]", "[0]", "[4294967295]", "[4294967296]", " []", "[ 2 ]"])); }
    t
}
fn cargs(r: &mut Rng) -> String {
    let n = r.n(4);
    let v: Vec<String> = (0..n).map(|_| format!("{}{}{}", pk(r, &["a", "b", "c", "a", "name", "_x", "9", "a-b", ""]), pk(r, &[": ", ":", " : "]), cty(r, 0))).collect();
    v.join(pk(r, &[", ", ",", " ,", " "]))
}
fn cname(r: &mut Rng) -> String { pk(r, &["scan", "load", "x", "item", "a1", "Scan", "9a", "a-b", "_", "", "é", "scan", "y"]).to_string() }
fn contract_text(r: &mut Rng) -> String {
    let nl = pk(r, &["\n", "\n", "\n", "\r\n"]);
    let mut s = String::new();
    for _ in 0..r.n(3) {
        match r.n(6) {
            0 => s.push_str(&format!("type {} = {{ {} }}{nl}", pk(r, &["Row", "Item", "row", "Row"]), cargs(r))),
            1 => s.push_str(&format!("type Row = {{{nl}  a: {},{nl}  b: {}{}{nl}}}{nl}", cty(r, 0), cty(r, 0), pk(r, &[",", "", " // c"]))),
            2 => s.push_str(&format!("use {} from \"local/{}\"{nl}", pk(r, &["Item", "A, B", "Item as X", "{ Item }", ""]), pk(r, &["a", "b-c", "", "A"]))),
            3 => s.push_str(&format!("// note{nl}")),
            4 => s.push_str(nl),
            _ => s.push_str(&format!("{}{nl}", pk(r, &["type", "use", " x", "}", "module", "type A = int", "use local/a { Item }", "enum E = a | b"]))),
        }
    }
    s.push_str(&format!("module:{}{nl}", pk(r, &["", "", "", " ", "\t"])));
    for _ in 0..r.n(5) {
        let ind = pk(r, &["  ", "  ", "  ", "  ", "    ", " ", "", "\t"]);
        let line = match r.n(12) {
            0 | 1 => format!("value {}: {}", cname(r), cty(r, 0)),
            2 => format!("stream {}: {} {}", cname(r), cty(r, 0), pk(r, &["latest-value", "lossless(4)", "loss-tolerant(8)", "lossless(0)", "lossless(4294967295)", "lossless(4294967296)", "lossless", "bogus(1)", "lossless(+1)", "lossless( 1)", "lossless(01)", "lossless()"])),
            3 | 4 => format!("{} {}({}){}", pk(r, &["async", "present"]), cname(r), cargs(r), pk(r, &[" -> unit", " -> int", " -> Row?", "", " ->", " -> option<int>", "-> unit", " -> unit "])),
            5 => format!("requires {}", pk(r, &["media.camera", "a", "", "a..b", "A.b", "a-b.c_d", ".", "a b"])),
            6 => { let tag = pk(r, &["scan-view", "scan", "Scan-view", "a-b", "-a", "a-"]).to_string(); let mut v = format!("view {tag}{}", pk(r, &[":", ":", ":", "", " :"]));
                for _ in 0..r.n(4) { v.push_str(nl); v.push_str(pk(r, &["    ", "    ", "    ", "  ", "      "])); v.push_str(&match r.n(6) {
                    0 | 1 => format!("prop {}: {}{}", cname(r), cty(r, 0), pk(r, &["", " = true", " = 1", " = \"s\"", " = null", " = 1.5", " = -1", " = [1]", " = tru", " = 9223372036854775808", " = -9223372036854775808", " = 1e3", " =", " = \"a\\u00e9\"", " = 01", " = -0", " = 1.0"])),
                    2 => format!("event {}({})", cname(r), cargs(r)),
                    3 => format!("command {}({}) {}", cname(r), cargs(r), pk(r, &["once", "replay-safe", "coalesce-latest", "", "twice"])),
                    4 => "// c".to_string(),
                    _ => pk(r, &["prop", "bogus x", "event x", "command x()", "prop x"]).to_string() }); }
                v }
            7 => "// comment".into(),
            8 => String::new(),
            9 => pk(r, &["value", "bogus x: int", "value x", "value : int", "async x", "stream x: int", "view x-y", "value x: int // c", "value x: int,", "value x: int y: int"]).to_string(),
            _ => format!("value {}: {}", pk(r, &["v1", "v2", "v3", "v4"]), cty(r, 0)),
        };
        s.push_str(ind); s.push_str(&line); s.push_str(pk(r, &["", "", "", " ", "\t"])); s.push_str(nl);
    }
    s
}

// Keep generation independent of both decoders. One edit in every
// fourth source, including Unicode, controls and delimiter transpositions.
fn review_sources(mut check: impl FnMut(&'static str, usize, u64, &[u8], Result<Vec<u8>,String>)) {
    let mut r=Rng(303);
    let ids=["local/scanner","local/a-b","local/x"];
    for i in 0..1_000_000 {
        let mut text=contract_text(&mut r);
        if i%4==3 { text=bytemut(&mut r,&text); }
        let id=ids[i%3];
        check("parse_read", i, 303, &(id,&text).ms_bytes(), contract(&text,id).map(String::into_bytes));
    }
    for (seed,rate) in [(101,40),(202,12)] {
        RATE.set(rate);
        let mut r=Rng(seed);
        for i in 0..500_000 {
            let mut text=module_toml(&mut r);
            if i%4==3 { text=bytemut(&mut r,&text); }
            check("module_schema_from_toml",i,seed,text.as_bytes(),ModuleSchema::from_toml(&text).map(|m|m.ms_bytes()));
            check("protocol_schema_from_toml",i,seed,text.as_bytes(),ProtocolSchema::from_toml(&text).map(|m|m.ms_bytes()));
        }
    }
    let mut r=Rng(8888);
    for i in 0..500_000 {
        let text=diagnostic_source(&mut r,i);
        check("module_schema_from_toml",i,8888,text.as_bytes(),ModuleSchema::from_toml(&text).map(|m|m.ms_bytes()));
        check("protocol_schema_from_toml",i,8888,text.as_bytes(),ProtocolSchema::from_toml(&text).map(|m|m.ms_bytes()));
    }
}

// Independent of the three historical populations. The auditor's 8888
// generator was not distributed. Reproduce its error classes over varied
// string slots, directly decoded predicates and flattened schema fields.
fn diagnostic_source(r: &mut Rng, i: usize) -> String {
    let mut text=format!("package_id='local/demo{i}'\nkind='app-local'\n");
    let mut cp=r.n(0x110000) as u32;
    if (0xd800..=0xdfff).contains(&cp) {cp=0xfeff;}
    let escape=match r.n(8) {
        0=>format!("\\u{:04X}",r.n(32)),
        1=>format!("\\u{:04X}",0xe000+r.n(0x1900)),
        2=>"\\uFEFF".into(),
        3=>"\\e".into(),
        4=>format!("\\u{:04X}",0x300+r.n(112)),
        5=>"\\u0000".into(),
        _=>format!("\\U{cp:08X}"),
    };
    let value=format!("\"{}{}{}\"",pk(r,&["","abc","\\t","\\\"","雪"]),escape,pk(r,&["","!","\\\\","'"]));
    let base="slices=[]\nproviders=[]\n";
    match i%12 {
        0=>text+=&format!("slices={value}\nproviders=[]"),
        1=>text+=&format!("slices=[]\nproviders=[{value}]"),
        2=>text+=&format!("{base}shapes=[{{name='s',fields=[{{name='x',type={{kind='int',min={value}}}}}]}}]"),
        3=>text+=&format!("{base}response_predicates={value}"),
        4=>text+=&format!("{base}published_values=[{{name='a',slice='s',type={{kind='list',item={{kind='int'}},max_len={value}}}}}]"),
        5=>text+=&format!("{base}activation_roots=[{{id='a',slice='s',kind='boot',prewarm_safe={value}}}]"),
        _=>{
            text+=base;
            let kind=pk(r,&["boot","a","delegate-hook","bad"]);
            let wide=pk(r,&["1","-4123358719813231449998813623460944","18446744073709551615","18446744073709551616","340282366920938463463374607431768211455","340282366920938463463374607431768211456","1e400"]);
            let root=format!("[[activation_roots]]\nid='r'\nslice='s'\nkind='{kind}'\n");
            let extra=match i%6 {
                0=>format!("k={wide}"),1=>format!("k=[{{v={wide}}}]"),
                2=>format!("nested={{x={wide}}}"),3=>format!("k={wide}\n[zzz]\nx=18446744073709551616"),
                4=>format!("k={wide}\n[[response_predicates]]\nname=1"),
                _=>format!("k={wide}\n[zzz]\nx={value}"),
            };
            let predicate=format!("[[response_predicates]]\nname='p'\noperation='x'\nlhs={{kind='int-lit',value=42}}\nop='eq'\nrhs={{kind='bool-lit',value=true}}\n{extra}\n");
            if ch(r,2) {text+=&root; text+=&predicate;} else {text+=&predicate; text+=&root;}
        }
    }
    if ch(r,2) {text=text.replace('\n',"\r\n");}
    text
}

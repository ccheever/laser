//! Rust oracle for the account origin and served paged envelopes.
//!
//! usage: envelope RUST_TREE WORK OUT
//!
//! Account: compiles the contract tests' account fixture and
//! apps/notebook-auth, opens each account frame with every reader and
//! admission, and opens seeded byte edits of it. From the opened plan it
//! derives plan edits (the exactAccount resource renamed or reshaped, an
//! account fetch, a served authority). For each it records Rust's
//! from_plan_account and decode_account of a frame built around the
//! edited origin.
//!
//! Paging: compiles PRODUCTS, the served source of contract-lower's
//! served_lowering tests, and its edits (an items pointer, URL queries,
//! the tests' single-reply uses). For each paging it records Rust's
//! from_plan_paged and decode_paged of the frame the tests' wrap_paging
//! builds, then seeded byte edits of one paged frame.
//!
//! Each record: name, op, reader, admission, input, aux, then Rust's
//! result (see suite.py for the layout).
use exact_plan::bytes::Writer;
use exact_plan::collection::{
    AccountPartition, Admission, CollectionPlan, Declaration, Error, Paging, Refusal,
    ACCOUNT_ORIGIN_DIGEST, DIGEST, SERVED_PAGED_DIGEST,
};
use exact_plan::{Plan, PlanError, StrId, TypeKind, Units};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

include!("record.rs");

fn intern(plan: &mut Plan, s: &str) -> StrId {
    plan.strings.push(s);
    StrId((plan.strings.len() - 1) as u32)
}

/// Origin edits a partition must refuse, or keep.
fn account_edits(base: &CollectionPlan) -> Vec<(&'static str, Plan, Declaration)> {
    let plan = base.plan().clone();
    let decl = base.declaration().clone();
    let account = plan
        .resources
        .iter()
        .position(|r| plan.str(r.source) == "exactAccount")
        .expect("an exactAccount resource");
    let ty = plan.resources[account].ty;
    let fields = plan.type_(ty).fields;
    let first = fields.start as usize;
    let number = plan.types.iter().position(|t| t.kind == TypeKind::Number);
    let string = plan.types.iter().position(|t| t.kind == TypeKind::String);
    let mut out = vec![("unchanged", plan.clone(), decl.clone())];
    let mut p = plan.clone();
    let id = intern(&mut p, "exactAccountX");
    p.resources[account].source = id;
    out.push(("renamed", p, decl.clone()));
    let mut p = plan.clone();
    let id = intern(&mut p, "status");
    p.fields[first].name = id;
    out.push(("field_name", p, decl.clone()));
    let mut p = plan.clone();
    let id = intern(&mut p, "subject");
    p.fields[first].name = id;
    out.push(("field_subject", p, decl.clone()));
    if let Some(n) = number {
        let mut p = plan.clone();
        p.fields[first].ty = exact_plan::TypesId(n as u32);
        out.push(("field_number", p, decl.clone()));
    }
    if let Some(s) = string {
        let mut p = plan.clone();
        p.resources[account].ty = exact_plan::TypesId(s as u32);
        out.push(("not_record", p, decl.clone()));
    }
    let mut p = plan.clone();
    p.types[ty.0 as usize].fields.len = 0;
    out.push(("no_fields", p, decl.clone()));
    for (i, fetch) in plan.fetches.iter().enumerate().take(2) {
        let mut p = plan.clone();
        let id = intern(&mut p, ["exactSignIn", "exactAccount"][i]);
        p.sources[fetch.source.0 as usize].name = id;
        out.push((["fetch_sign_in", "fetch_account"][i], p, decl.clone()));
    }
    let mut d = decl.clone();
    d.authority = 2;
    out.push(("served_authority", plan.clone(), d));
    out
}

fn account(out: &mut Out, name: &str, compiled: &[u8]) {
    for reader in 0..4 {
        for admission in 0..3 {
            out.decode_account(name, compiled, reader, admission);
        }
    }
    let (plan, _) = CollectionPlan::decode_account(compiled, Admission::Open, CollectionPlan::decode).unwrap();
    let settings_len = u32::from_le_bytes(compiled[12..16].try_into().unwrap()) as usize;
    let origin_at = 16 + settings_len + 4;
    let origin = &compiled[origin_at..];
    // The origin alone is no account frame: decode_with_account reads it.
    for reader in 0..4 {
        out.decode_account(&format!("{name}#origin"), origin, reader, OPEN);
    }
    let mut edits: Vec<(String, Vec<u8>)> = vec![];
    for cut in [0, 3, 4, 11, 12, 15, 16, 17, 20, 21, 30, compiled.len() - 1] {
        edits.push((format!("cut{cut}"), compiled[..cut].to_vec()));
    }
    let mut e = compiled.to_vec();
    e.push(0);
    edits.push(("trailing".into(), e));
    let mut e = compiled.to_vec();
    e[4..12].copy_from_slice(&DIGEST.to_le_bytes());
    edits.push(("anonymous_digest".into(), e));
    let mut e = compiled.to_vec();
    e[0] = b'X';
    edits.push(("magic".into(), e));
    let policy = |p: u8| frame(ACCOUNT_ORIGIN_DIGEST, [&[p], origin]);
    edits.push(("policy1".into(), policy(1)));
    edits.push(("policy255".into(), policy(255)));
    edits.push(("settings_extra".into(), frame(ACCOUNT_ORIGIN_DIGEST, [&[0, 0], origin])));
    edits.push(("settings_empty".into(), frame(ACCOUNT_ORIGIN_DIGEST, [&[], origin])));
    let mut bad = origin.to_vec();
    bad[0] = b'X';
    edits.push(("origin_magic".into(), frame(ACCOUNT_ORIGIN_DIGEST, [&[0], &bad])));
    let mut e = compiled.to_vec();
    let at = 16 + settings_len;
    let n = u32::from_le_bytes(e[at..at + 4].try_into().unwrap()) + 1;
    e[at..at + 4].copy_from_slice(&n.to_le_bytes());
    edits.push(("origin_long".into(), e));
    for (edit, bytes) in &edits {
        out.decode_account(&format!("{name}#{edit}"), bytes, 1, OPEN);
    }
    for (edit, p, d) in account_edits(&plan) {
        let Ok((_, inner)) = CollectionPlan::from_plan(p.clone(), d.clone()) else {
            eprintln!("skip {name}#{edit}: from_plan refuses it");
            continue;
        };
        let label = format!("{name}#{edit}");
        out.head(&label, 3, 3, OPEN, &inner, b"");
        match CollectionPlan::from_plan_account(p, d, &AccountPartition::keep_sealed()) {
            Ok((plan, bytes)) => {
                out.bytes.push(0);
                let _ = plan;
                put(&mut out.bytes, &bytes);
            }
            Err(e) => error(&mut out.bytes, &e),
        }
        out.decode_account(&label, &frame(ACCOUNT_ORIGIN_DIGEST, [&[0], &inner]), 3, OPEN);
    }
}

/// The served PRODUCTS source and single-reply uses of contract-lower's tests.
fn served_tests(tree: &Path) -> (String, Vec<String>) {
    let text = fs::read_to_string(tree.join("contract/lower/tests/served_lowering.rs")).unwrap();
    let start = text.find("const PRODUCTS: &str = r#\"").unwrap() + "const PRODUCTS: &str = r#\"".len();
    let products = text[start..start + text[start..].find("\"#;").unwrap()].to_string();
    let block = &text[text.find("const SINGLE_REPLY_USES").unwrap()..];
    let block = &block[..block.find("];").unwrap()];
    let uses = block
        .lines()
        .filter_map(|l| l.trim().strip_prefix("(\""))
        .map(|l| l[..l.find("\", ").unwrap()].replace("\\n", "\n"))
        .collect();
    (products, uses)
}

fn compile(work: &Path, name: &str, source: &str) -> Option<(CollectionPlan, Vec<u8>)> {
    let dir = work.join("apps").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("app.contract"), source).unwrap();
    match contract::compile_path_ported(&dir.join("app.contract")) {
        Ok(contract::PortCompiled::Collection(c)) => Some((c.plan, c.envelope)),
        Ok(_) => panic!("{name}: no collection"),
        Err(e) => {
            eprintln!("skip {name}: {:?}", e.first().map(|e| &e.message));
            None
        }
    }
}

fn paging(out: &mut Out, tree: &Path, work: &Path) {
    let (products, uses) = served_tests(tree);
    const URL: &str = "  url \"https://products.example/items\"\n";
    assert_eq!(products.matches(URL).count(), 1);
    let pointed = |query: &str| {
        products.replacen(URL, &format!("  url \"https://products.example/items{query}\"\n  pointer \"/items\"\n"), 1)
    };
    let cursor = |p: &str, q: &str| Paging::new(50, Some((p.into(), q.into())));
    let (plain, plain_bytes) = compile(work, "products", &products).unwrap();
    for cap in [0, 1, 50, 1000, 1001, 65535] {
        paged(out, &format!("products#link{cap}"), &plain, &plain_bytes, &Paging::new(cap, None));
    }
    paged(out, "products#unpointed_cursor", &plain, &plain_bytes, &cursor("/next", "cursor"));
    let (items, items_bytes) = compile(work, "items", &pointed("")).unwrap();
    let long = "x".repeat(256);
    let longer = "x".repeat(257);
    let wide = "\u{e9}".repeat(128);
    let pagings: Vec<(&str, Paging)> = vec![
        ("link", Paging::new(50, None)),
        ("cursor", cursor("/next", "cursor")),
        ("cap1000", Paging::new(1000, Some(("/next".into(), "cursor".into())))),
        ("cap1001", Paging::new(1001, Some(("/next".into(), "cursor".into())))),
        ("same_pointer", cursor("/items", "c")),
        ("under_items", cursor("/items/next", "c")),
        ("over_items", cursor("", "c")),
        ("root", cursor("/", "c")),
        ("relative", cursor("next", "c")),
        ("escaped", cursor("/a~1b/c~0d", "c")),
        ("bad_escape", cursor("/a~2", "c")),
        ("nested", cursor("/meta/next", "c")),
        ("empty_query", cursor("/next", "")),
        ("space", cursor("/next", "a b")),
        ("tab", cursor("/next", "a\tb")),
        ("nbsp", cursor("/next", "a\u{a0}")),
        ("nel", cursor("/next", "a\u{85}")),
        ("ogham", cursor("/next", "a\u{1680}")),
        ("en_quad", cursor("/next", "\u{2000}")),
        ("hair", cursor("/next", "\u{200a}")),
        ("zero_width", cursor("/next", "a\u{200b}")),
        ("line_sep", cursor("/next", "\u{2028}")),
        ("narrow", cursor("/next", "\u{202f}")),
        ("math", cursor("/next", "\u{205f}")),
        ("ideographic", cursor("/next", "\u{3000}")),
        ("del", cursor("/next", "a\u{7f}")),
        ("c1", cursor("/next", "a\u{9f}")),
        ("nul", cursor("/next", "a\u{0}")),
        ("question", cursor("/next", "a?")),
        ("amp", cursor("/next", "a&")),
        ("equals", cursor("/next", "a=")),
        ("hash", cursor("/next", "#")),
        ("plus", cursor("/next", "a+b")),
        ("percent", cursor("/next", "a%62")),
        ("accent", cursor("/next", "caf\u{e9}")),
        ("replacement", cursor("/next", "\u{fffd}")),
        ("emoji", cursor("/next", "\u{1f600}")),
        ("long", cursor("/next", &long)),
        ("longer", cursor("/next", &longer)),
        ("wide", cursor("/next", &wide)),
    ];
    for (label, p) in &pagings {
        paged(out, &format!("items#{label}"), &items, &items_bytes, p);
    }
    let queries = [
        "?keep=1&cur%73or=old",
        "?keep=1&cursor=old",
        "?a%2Bb=old",
        "?a+b=old",
        "?other=old",
        "?x=1#&cursor=2",
        "#?cursor=1",
        "?cursor",
        "?&&cursor&",
        "?=cursor",
        "?%ZZ=1&%=2",
        "?%FF%FE=1",
        "?%EF%BF%BD=1",
        "?%E2%80=1",
        "?%F0%9F%98=1&%C0%80=2",
        "?caf%C3%A9=1",
        "?caf%c3%a9=1",
        "?a b=1",
        "??cursor=1",
        "?x&cursor=",
    ];
    let names = ["cursor", "a+b", "a b", "caf\u{e9}", "\u{fffd}", "\u{fffd}\u{fffd}", "?cursor", "%", "%ZZ", "x"];
    for (i, q) in queries.iter().enumerate() {
        let Some((plan, bytes)) = compile(work, &format!("query{i}"), &pointed(q)) else {
            continue;
        };
        for name in names {
            paged(out, &format!("query{i}#{name}"), &plan, &bytes, &cursor("/next", name));
        }
    }
    const VIEW: &str = "  view:\n";
    for (i, site) in uses.iter().enumerate() {
        for (j, s) in [site.clone(), site.replace("products()", "fallback()")].iter().enumerate() {
            let source = pointed("").replacen(VIEW, &format!("{s}{VIEW}"), 1);
            if let Some((plan, bytes)) = compile(work, &format!("use{i}_{j}"), &source) {
                paged(out, &format!("use{i}_{j}#link"), &plan, &bytes, &Paging::new(50, None));
            }
        }
    }
    // Plan edits Rust's validation reads.
    let fetch = items.declaration().served.as_ref().unwrap().source.0 as usize;
    let edits: Vec<(&str, Box<dyn Fn(&mut Plan)>)> = vec![
        ("post", Box::new(|p: &mut Plan| { let id = intern(p, "POST"); p.fetches[fetch].method = id; })),
        ("get_lower", Box::new(|p: &mut Plan| { let id = intern(p, "get"); p.fetches[fetch].method = id; })),
        ("body", Box::new(|p: &mut Plan| { let id = intern(p, "{}"); p.fetches[fetch].body = id; })),
        ("pointer_root", Box::new(|p: &mut Plan| { let id = intern(p, ""); p.fetches[fetch].pointer = id; })),
        ("pointer_bad", Box::new(|p: &mut Plan| { let id = intern(p, "items"); p.fetches[fetch].pointer = id; })),
        ("pointer_next", Box::new(|p: &mut Plan| { let id = intern(p, "/next/items"); p.fetches[fetch].pointer = id; })),
        ("url_collides", Box::new(|p: &mut Plan| { let id = intern(p, "https://x.example/?cursor=1"); p.fetches[fetch].url = id; })),
        ("url_fragment", Box::new(|p: &mut Plan| { let id = intern(p, "https://x.example/?a=1#&cursor=2"); p.fetches[fetch].url = id; })),
        ("url_fragment_query", Box::new(|p: &mut Plan| { let id = intern(p, "https://x.example/#?cursor=1"); p.fetches[fetch].url = id; })),
        ("url_query_fragment", Box::new(|p: &mut Plan| { let id = intern(p, "https://x.example/?cursor#x"); p.fetches[fetch].url = id; })),
    ];
    for (label, edit) in edits {
        let mut p = items.plan().clone();
        edit(&mut p);
        let d = items.declaration().clone();
        let Ok((plan, bytes)) = CollectionPlan::from_plan(p, d) else {
            eprintln!("skip items#{label}: from_plan refuses it");
            continue;
        };
        for (which, pg) in [("link", Paging::new(50, None)), ("cursor", cursor("/next", "cursor"))] {
            paged(out, &format!("items#{label}_{which}"), &plan, &bytes, &pg);
        }
    }
    // A served plan is no account origin.
    for reader in [2, 3] {
        out.decode_account("items#account_frame", &frame(ACCOUNT_ORIGIN_DIGEST, [&[0], &items_bytes]), reader, OPEN);
    }
    out.head("items#account", 3, 2, OPEN, &items_bytes, b"");
    match CollectionPlan::from_plan_account(items.plan().clone(), items.declaration().clone(), &AccountPartition::keep_sealed()) {
        Ok((_, bytes)) => {
            out.bytes.push(0);
            put(&mut out.bytes, &bytes);
        }
        Err(e) => error(&mut out.bytes, &e),
    }
    // Byte edits of one paged frame, and every reader of an unpaged one.
    let good = frame(SERVED_PAGED_DIGEST, [&settings(&cursor("/next", "cursor")), &items_bytes]);
    for reader in 0..4 {
        for admission in 0..3 {
            out.decode_paged("items#frame", &good, reader, admission);
        }
        out.decode_paged("items#unpaged", &items_bytes, reader, OPEN);
    }
    let s_len = u32::from_le_bytes(good[12..16].try_into().unwrap()) as usize;
    let mut edits: Vec<(String, Vec<u8>)> = vec![];
    for cut in [0, 3, 4, 11, 12, 15, 16, 17, 20, 16 + s_len - 1, 16 + s_len, 16 + s_len + 3, 16 + s_len + 4, good.len() - 1] {
        edits.push((format!("cut{cut}"), good[..cut].to_vec()));
    }
    let mut e = good.clone();
    e.push(7);
    edits.push(("trailing".into(), e));
    let mut e = good.clone();
    e[4..12].copy_from_slice(&DIGEST.to_le_bytes());
    edits.push(("plain_digest".into(), e));
    let mut e = good.clone();
    e[4..12].copy_from_slice(&ACCOUNT_ORIGIN_DIGEST.to_le_bytes());
    edits.push(("account_digest".into(), e));
    let mut extra = settings(&cursor("/next", "cursor"));
    extra.push(0);
    edits.push(("settings_extra".into(), frame(SERVED_PAGED_DIGEST, [&extra, &items_bytes])));
    for (label, s) in [
        ("kind2", raw_settings(2, "", "", 50)),
        ("link_pointer", raw_settings(0, "/next", "", 50)),
        ("link_query", raw_settings(0, "", "cursor", 50)),
        ("cursor_empty", raw_settings(1, "", "", 50)),
        ("cap0", raw_settings(1, "/next", "cursor", 0)),
    ] {
        edits.push((label.into(), frame(SERVED_PAGED_DIGEST, [&s, &items_bytes])));
    }
    let mut bad = raw_settings(1, "/nex", "cursor", 50);
    bad[5] = 0xff;
    edits.push(("pointer_utf8".into(), frame(SERVED_PAGED_DIGEST, [&bad, &items_bytes])));
    let mut short = raw_settings(1, "/next", "cursor", 50);
    short.truncate(short.len() - 1);
    edits.push(("settings_short".into(), frame(SERVED_PAGED_DIGEST, [&short, &items_bytes])));
    let mut e = good.clone();
    let at = 16 + s_len + 4;
    e[at] = b'X';
    edits.push(("served_magic".into(), e));
    for (label, bytes) in &edits {
        out.decode_paged(&format!("items#{label}"), bytes, 1, OPEN);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tree = PathBuf::from(&args[1]);
    let work = PathBuf::from(&args[2]);
    let mut out = Out { bytes: vec![], count: 0 };
    let fixture = tree.join("contract/tests/fixtures/account/app.contract");
    let compiled = contract::compile_path_collection_mapped(&fixture).unwrap();
    account(&mut out, "account", &compiled.envelope);
    let auth = tree.join("apps/notebook-auth/app.contract");
    match contract::compile_path_ported(&auth) {
        Ok(contract::PortCompiled::Collection(c)) if c.envelope[4..12] == ACCOUNT_ORIGIN_DIGEST.to_le_bytes() => {
            account(&mut out, "notebook-auth", &c.envelope)
        }
        _ => eprintln!("skip notebook-auth: no account envelope"),
    }
    paging(&mut out, &tree, &work);
    fs::File::create(Path::new(&args[3])).unwrap().write_all(&out.bytes).unwrap();
    println!("{} cases", out.count);
}

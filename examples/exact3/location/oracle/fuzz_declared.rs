use exact_location::*;
use std::collections::BTreeSet;

mod k {
    include!(env!("LOC_BINDINGS"));
}

#[allow(dead_code, unused_imports)]
mod frames {
    include!("frames.rs");
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.below(den) < num
    }
    fn pick<'a, T: Copy>(&mut self, items: &'a [T]) -> T {
        items[self.below(items.len())]
    }
}

fn k_bytes(mem: &[u32], p: usize) -> Vec<u8> {
    if p == 0 {
        return Vec::new();
    }
    let len = mem[p] as usize;
    mem[p + 1..p + 1 + len].iter().map(|&n| n as u8).collect()
}

fn k_text(mem: &[u32], p: usize) -> String {
    String::from_utf8(k_bytes(mem, p)).unwrap()
}

fn k_reason(code: u32) -> Reason {
    use Reason::*;
    [
        Table,
        Syntax,
        Escape,
        Utf8,
        UnknownRoute,
        UnknownParameter,
        Duplicate,
        Missing,
        Type,
        Placement,
        Limit,
    ][code as usize - 1]
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Absent,
    Text(String),
    Names(BTreeSet<String>),
    Err(Reason, String, String),
}

fn from_rust_text(r: Result<String, Refusal>) -> Outcome {
    match r {
        Ok(s) => Outcome::Text(s),
        Err(e) => Outcome::Err(e.reason, e.detail, e.fix.to_string()),
    }
}

fn from_rust_names(r: Result<BTreeSet<String>, Refusal>) -> Outcome {
    match r {
        Ok(s) => Outcome::Names(s),
        Err(e) => Outcome::Err(e.reason, e.detail, e.fix.to_string()),
    }
}

fn from_rust_key(r: Result<Option<String>, Refusal>) -> Outcome {
    match r {
        Ok(Some(s)) => Outcome::Text(s),
        Ok(None) => Outcome::Absent,
        Err(e) => Outcome::Err(e.reason, e.detail, e.fix.to_string()),
    }
}

fn call_k(mem: &mut Vec<u32>, op: u32, raw: &[u8], cfg: &str) -> Outcome {
    call_k_key(mem, op, raw, &[], cfg)
}

fn call_k_key(mem: &mut Vec<u32>, op: u32, raw: &[u8], key: &[u8], cfg: &str) -> Outcome {
    loop {
        let h = k::loc_call(mem, op, raw, key, cfg.as_bytes()).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        if mem[2] != 0 {
            return Outcome::Err(
                k_reason(mem[2]),
                k_text(mem, mem[3] as usize),
                k_text(mem, mem[4] as usize),
            );
        }
        if op == 29 {
            let bytes = k_bytes(mem, h);
            let mut set = BTreeSet::new();
            let mut i = 0;
            while i < bytes.len() {
                if i + 8 > bytes.len() {
                    // Pre-fix raw newline output fallback so mismatches are reported cleanly instead of panicking.
                    set.insert(format!("<unframed:{}>", String::from_utf8_lossy(&bytes)));
                    return Outcome::Names(set);
                }
                let len = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap()) as usize;
                i += 8;
                if i + len > bytes.len() {
                    set.insert(format!("<unframed:{}>", String::from_utf8_lossy(&bytes)));
                    return Outcome::Names(set);
                }
                set.insert(String::from_utf8(bytes[i..i + len].to_vec()).unwrap());
                i += len;
            }
            return Outcome::Names(set);
        }
        if h == 0 && (op == 31 || (33..=36).contains(&op)) {
            return Outcome::Absent;
        }
        return Outcome::Text(k_text(mem, h));
    }
}

const CLEAN_NAMES: &[&str] = &["home", "inbox", "detail", "page", "item", "missing", "notfound", "a", "b", "c-d", "_x"];
const ADV_NAMES: &[&str] = &[
    "home", "inbox", "detail", "page", "missing", "notfound",
    "", "a\nb", "a\rb", "a|b", "a,b", "a:b", "a+b", "~a", "%20", "!", ">", "a\0b", "café", "1bad", "-a", "a-",
];

const CLEAN_PATTERNS: &[&str] = &[
    "/", "/home", "/inbox", "/detail", "/:id", "/:slug", "/items/:id",
    "/a/:x/:y", "/a/:x/b", "/page/:slug", "/missing", "/other", "/t1/:id", "/t2",
];
const ADV_PATTERNS: &[&str] = &[
    "/", "/home", "/inbox", "/detail", "/:id", "/:slug", "/items/:id",
    "/:id/:id", "/:", "/:_priv", "/:1bad", "/Bad", "/a//b", "/a/",
    ":id", ":slug", ":a/:b", "home", "a/:id", ":", "::slug", "", "a", "a/b",
];

const PARAMS_POOL: &[&str] = &["id", "slug", "x", "y", "_priv", "", "a,b", "a\nb", "~k"];
const QUERIES_POOL: &[&str] = &["q", "a", "id", "sort", "_priv", "", "a,b", "a\nb", "~k"];

const DOMAINS: &[frames::Domain] = &[
    None,
    Some(&[]),
    Some(&["about"]),
    Some(&["about", "faq"]),
    Some(&[""]),
    Some(&["about", "about"]),
    Some(&["a,b", "~c", "x|y", "a\nb"]),
    Some(&["home"]),
];

const ENUM_VARIANTS: &[&[&str]] = &[
    &[],
    &[""],
    &["a"],
    &["a", "b"],
    &["a", "a"],
    &["a+b", "x:y"],
    &["1", "true"],
];

const URLS: &[&str] = &[
    "/", "/home", "/inbox", "/detail", "/detail/42",
    "/detail?_context=%2Finbox", "/detail?_context=%2Fhome&q=1",
    "/about", "/faq", "/nope", "/nope?q=1&id=2", "/nope?id=abc",
    "/nope#frag", "/home#sec", "/home#", "/a/../home", "/a//b",
    "/%2F", "/%ZZ", "", "noslash", "/items/42?q=hi#top", "/a\\b",
    "/nope?_context=%2Fhome", "/t1/42", "/a/1/2", "/a/true/b",
    "/a\nb", "~%20", "/detail?q=a+b", "/other",
];

const REDIRECT_FROM: &[&str] = &["/old", "/old/:id", "/home", "/go/:x", "bad", "/:slug"];
const REDIRECT_MAPS: &[&[(&str, &str)]] = &[&[], &[("id", "id")], &[("slug", "id")], &[("x", "x"), ("y", "id")]];
const REDIRECT_STATUSES: &[u16] = &[301, 302, 307, 308, 200];
const ORIGINS: &[Option<&str>] = &[
    None,
    None,
    Some(""),
    Some("https://notes.example/"),
    Some(" \thttps://x///\u{1680}"),
    Some("\u{2003}https://a\u{a0}"),
    Some("\u{200b}x\u{3000}"),
    Some("/"),
    Some("  "),
    Some("caf\u{e9}/"),
];
const POLICIES: &[WindowPolicy] = &[
    WindowPolicy::Current,
    WindowPolicy::Reuse,
    WindowPolicy::Single,
    WindowPolicy::New,
];
const MODES: usize = 9;
const WELL_TYPED: &[&str] = &["id", "slug", "x", "view", "mode", "q", "sort"];
const WELL_ENUMS: &[&[&str]] = &[&["a"], &["a", "b"], &["1", "true"]];
const VALUES: &[&str] = &[
    "42", "1", "0", "007", "-3", "true", "false", "a", "b", "about", "faq", "a%20b", "x%2Fy",
    "9007199254740992", "", "%ZZ", "caf%C3%A9", "a+b", "..",
];

// A URL written from one row of the generated table: values in its captures,
// declared and typed query names, a context and a fragment.
fn compose(rng: &mut Rng, rows: &[Declared], queries: &[&str], typed: &[DeclaredParam], out: &mut String) {
    out.clear();
    let index = rng.below(rows.len());
    let pattern = rows[index].pattern;
    if pattern.len() <= 1 {
        out.push_str(pattern);
    } else {
        for seg in pattern.strip_prefix('/').unwrap_or(pattern).split('/') {
            out.push('/');
            out.push_str(if seg.starts_with(':') { rng.pick(VALUES) } else { seg });
        }
    }
    let pairs = rng.below(4);
    for i in 0..pairs {
        out.push(if i == 0 { '?' } else { '&' });
        let own: Vec<&str> = typed.iter().filter(|p| p.route_index == index).map(|p| p.name).collect();
        match rng.below(6) {
            0 => {
                out.push_str("_context=");
                out.push_str(&frames::esc(rows[rng.below(rows.len())].pattern));
                continue;
            }
            1 | 2 if !own.is_empty() => out.push_str(own[rng.below(own.len())]),
            3 | 4 if !queries.is_empty() => out.push_str(queries[rng.below(queries.len())]),
            _ => out.push_str(rng.pick(QUERIES_POOL)),
        }
        out.push('=');
        out.push_str(rng.pick(VALUES));
    }
    if rng.chance(1, 5) {
        out.push('#');
        out.push_str(rng.pick(VALUES));
    }
}

fn gen_kind(rng: &mut Rng) -> Kind<'static> {
    match rng.below(6) {
        0 => Kind::Text,
        1 => Kind::Uint,
        2 => Kind::Bool,
        3 => Kind::SafeUint,
        4 => Kind::SafeInt,
        _ => Kind::Enum(rng.pick(ENUM_VARIANTS)),
    }
}

fn main() {
    let total: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);

    let mut mem = vec![0u32; 65536];

    // Check undeclared() (op 78) directly.
    {
        let rust_u = from_rust_text(Err(undeclared()));
        let k_u = call_k(&mut mem, 78, &[], "");
        assert_eq!(rust_u, k_u, "undeclared() mismatch");
    }

    let mut rng = Rng(0x4c4f_4341_5449_4f4e);
    let mut matched: u64 = 0;
    let mut failed: u64 = 0;
    let mut ok_count: u64 = 0;
    let mut err_count: u64 = 0;

    let mut rows: Vec<Declared<'static>> = Vec::with_capacity(6);
    let mut domains: Vec<frames::Domain> = Vec::with_capacity(6);
    let mut params: Vec<&'static str> = Vec::with_capacity(4);
    let mut queries: Vec<&'static str> = Vec::with_capacity(4);
    let mut typed: Vec<DeclaredParam<'static>> = Vec::with_capacity(4);
    let mut redirects: Vec<Redirect<'static>> = Vec::with_capacity(2);
    let mut policies: Vec<WindowPolicy> = Vec::with_capacity(8);
    let mut composed = String::with_capacity(128);
    let mut keys: u64 = 0;
    let mut by_mode = [0u64; MODES];
    let mut answered_by_mode = [0u64; MODES];

    const VALID_ROWS: &[(&str, &str)] = &[
        ("home", "/home"),
        ("inbox", "/inbox"),
        ("detail", "/detail"),
        ("item", "/items/:id"),
        ("page", "/page/:slug"),
        ("other", "/other"),
        ("tab1", "/t1/:id"),
        ("tab2", "/t2"),
        ("sub", "/a/:x/b"),
        ("root", "/"),
    ];

    for case in 0..total {
        // 20% well-formed tables, 20% general clean tables, 60% unrestricted adversarial tables.
        let well_formed = case < total / 5;
        let adv = case >= (total * 2) / 5;
        rows.clear();
        domains.clear();
        params.clear();
        queries.clear();
        typed.clear();
        redirects.clear();
        policies.clear();

        let n_rows = if well_formed {
            1 + rng.below(5)
        } else if adv {
            rng.below(7)
        } else {
            1 + rng.below(5)
        };
        if well_formed {
            let mut used = 0u32;
            for i in 0..n_rows {
                let mut pick = rng.below(VALID_ROWS.len());
                while (used & (1u32 << pick)) != 0 {
                    pick = (pick + 1) % VALID_ROWS.len();
                }
                used |= 1u32 << pick;
                let (name, pattern) = VALID_ROWS[pick];
                let notfound = i + 1 == n_rows && n_rows > 1 && rng.chance(1, 3);
                let tab = rng.chance(2, 5);
                let parent = if i > 0 && rng.chance(1, 2) {
                    Some(rng.below(i))
                } else {
                    None
                };
                let dom: frames::Domain = if pattern.contains(':') && rng.chance(1, 3) {
                    rng.pick(&[Some(&["about"][..]), Some(&["about", "faq"][..])])
                } else {
                    None
                };
                domains.push(dom);
                rows.push(Declared {
                    name,
                    pattern,
                    parent,
                    tab,
                    notfound,
                    pages: frames::page(dom),
                });
            }
        } else {
            for _ in 0..n_rows {
                let name = if adv && rng.chance(2, 5) {
                    rng.pick(ADV_NAMES)
                } else {
                    rng.pick(CLEAN_NAMES)
                };
                let pattern = if adv && rng.chance(2, 5) {
                    rng.pick(ADV_PATTERNS)
                } else {
                    rng.pick(CLEAN_PATTERNS)
                };
                let tab = rng.chance(2, 5);
                let notfound = if adv {
                    rng.chance(1, 3)
                } else {
                    rng.chance(1, 5) && !tab
                };
                let parent = if rng.chance(1, 2) {
                    None
                } else if adv && rng.chance(1, 4) {
                    Some(if rng.chance(1, 2) { n_rows } else { 99 })
                } else if n_rows > 0 {
                    Some(rng.below(n_rows))
                } else {
                    None
                };
                let dom: frames::Domain = if rng.chance(1, 4) {
                    if adv {
                        rng.pick(DOMAINS)
                    } else {
                        rng.pick(&DOMAINS[..4])
                    }
                } else {
                    None
                };
                domains.push(dom);
                rows.push(Declared {
                    name,
                    pattern,
                    parent,
                    tab,
                    notfound,
                    pages: frames::page(dom),
                });
            }
        }

        // Avoid Rust's own panic at model.rs:638 (&pattern[1..]) when a live row with
        // empty pattern "" has StaticPages (either directly or via another row sharing its name).
        for i in 0..rows.len() {
            if !rows[i].notfound && rows[i].pattern.is_empty() {
                let target = rows[i].name;
                for j in 0..rows.len() {
                    if rows[j].name == target && rows[j].pages.is_some() {
                        rows[j].pages = None;
                        domains[j] = None;
                    }
                }
            }
        }

        if well_formed {
            params.extend_from_slice(&["id", "slug", "x", "y"]);
        } else {
            let n_params = rng.below(4);
            for _ in 0..n_params {
                params.push(if adv {
                    rng.pick(PARAMS_POOL)
                } else {
                    rng.pick(&PARAMS_POOL[..4])
                });
            }
        }
        let n_queries = rng.below(4);
        for _ in 0..n_queries {
            queries.push(if adv {
                rng.pick(QUERIES_POOL)
            } else {
                rng.pick(&QUERIES_POOL[..4])
            });
        }

        // Every entry point takes the same share of the cases.
        let mode = (case % MODES as u64) as usize;
        let use_typed = matches!(mode, 3 | 4 | 5 | 7 | 8);
        if use_typed {
            let n_typed = rng.below(4);
            for _ in 0..n_typed {
                let route_index = if adv && rng.chance(1, 5) {
                    n_rows + rng.below(2)
                } else if n_rows > 0 {
                    rng.below(n_rows)
                } else {
                    0
                };
                let name = if adv {
                    rng.pick(PARAMS_POOL)
                } else if well_formed {
                    rng.pick(WELL_TYPED)
                } else {
                    rng.pick(&PARAMS_POOL[..5])
                };
                let kind = match gen_kind(&mut rng) {
                    Kind::Enum(_) if well_formed => Kind::Enum(rng.pick(WELL_ENUMS)),
                    kind => kind,
                };
                let required = rng.chance(1, 2);
                let identity = rng.chance(1, 3);
                let default_value = match rng.below(5) {
                    0 => None,
                    1 => Some(""),
                    2 => Some("1"),
                    3 => Some("a"),
                    _ => Some("a:b"),
                };
                typed.push(DeclaredParam {
                    route_index,
                    name,
                    kind,
                    required,
                    identity,
                    default_value,
                });
            }
        }
        if mode == 5 || mode >= 7 {
            let n_red = rng.below(3);
            for _ in 0..n_red {
                let to_route = if !rows.is_empty() && rng.chance(3, 4) {
                    rows[rng.below(rows.len())].name
                } else {
                    rng.pick(CLEAN_NAMES)
                };
                redirects.push(Redirect {
                    from_pattern: rng.pick(REDIRECT_FROM),
                    to_route,
                    param_map: rng.pick(REDIRECT_MAPS),
                    status: rng.pick(REDIRECT_STATUSES),
                });
            }
        }

        if mode == 7 {
            let n_policies = rng.below(rows.len() + 2);
            for _ in 0..n_policies {
                policies.push(rng.pick(POLICIES));
            }
        }
        if !rows.is_empty() && rng.chance(if adv { 1 } else { 3 }, 4) {
            compose(&mut rng, &rows, &queries, &typed, &mut composed);
        } else {
            composed.clear();
            composed.push_str(rng.pick(URLS));
        }
        let url = composed.as_str();
        let cfg = frames::config(&rows, &domains, &params, &queries, &typed, &redirects, &policies);

        let (op_name, rust_out, k_out) = match mode {
            0 => (
                "canonical(None)",
                from_rust_text(canonical(&rows, &params, &queries, None)),
                call_k(&mut mem, 26, &[], &cfg),
            ),
            1 => (
                "canonical(Some)",
                from_rust_text(canonical(&rows, &params, &queries, Some(url))),
                call_k(&mut mem, 25, url.as_bytes(), &cfg),
            ),
            2 => (
                "canonical_with_fragment",
                from_rust_text(canonical_with_fragment(&rows, &params, &queries, Some(url))),
                call_k(&mut mem, 27, url.as_bytes(), &cfg),
            ),
            3 => (
                "canonical_typed(no_frag)",
                from_rust_text(canonical_typed(&rows, &params, &queries, &typed, false, Some(url))),
                call_k(&mut mem, 28, url.as_bytes(), &cfg),
            ),
            4 => (
                "canonical_typed(frag)",
                from_rust_text(canonical_typed(&rows, &params, &queries, &typed, true, Some(url))),
                call_k(&mut mem, 27, url.as_bytes(), &cfg),
            ),
            5 => {
                let allow_frag = rng.chance(1, 2);
                let raw = if rng.chance(1, 5) { None } else { Some(url) };
                let op = if raw.is_none() {
                    26
                } else if allow_frag {
                    27
                } else {
                    28
                };
                (
                    "canonical_resolved",
                    from_rust_text(canonical_resolved(
                        &rows, &params, &queries, &typed, &redirects, allow_frag, raw,
                    )),
                    call_k(&mut mem, op, raw.unwrap_or("").as_bytes(), &cfg),
                )
            }
            7 => {
                let origin = rng.pick(ORIGINS);
                (
                    "canonical_entity_key",
                    from_rust_key(canonical_entity_key(
                        &rows, &params, &queries, &typed, &redirects, &policies, origin, url,
                    )),
                    call_k_key(&mut mem, 31, url.as_bytes(), origin.unwrap_or("").as_bytes(), &cfg),
                )
            }
            8 => {
                let origin = rng.pick(ORIGINS);
                let policy = rng.pick(POLICIES);
                (
                    "canonical_entity_key_for_policy",
                    from_rust_key(canonical_entity_key_for_policy(
                        &rows, &params, &queries, &typed, &redirects, policy, origin, url,
                    )),
                    call_k_key(&mut mem, 33 + policy.as_u32(), url.as_bytes(), origin.unwrap_or("").as_bytes(), &cfg),
                )
            }
            _ => {
                let n_addr = rng.below(5);
                let mut addrs = BTreeSet::new();
                for _ in 0..n_addr {
                    if !rows.is_empty() && rng.chance(1, 3) {
                        let mut address = String::new();
                        compose(&mut rng, &rows, &queries, &typed, &mut address);
                        addrs.insert(address);
                    } else {
                        addrs.insert(rng.pick(URLS).to_string());
                    }
                }
                let raw = addrs
                    .iter()
                    .map(|s| frames::field(s))
                    .collect::<Vec<_>>()
                    .join("\n");
                (
                    "match_route_names",
                    from_rust_names(match_route_names(&rows, &params, &queries, &addrs)),
                    call_k(&mut mem, 29, raw.as_bytes(), &cfg),
                )
            }
        };

        by_mode[mode] += 1;
        if mode >= 7 && matches!(rust_out, Outcome::Text(_)) {
            keys += 1;
        }
        if matches!(rust_out, Outcome::Err(..)) {
            err_count += 1;
        } else {
            ok_count += 1;
            answered_by_mode[mode] += 1;
        }
        if rust_out == k_out {
            matched += 1;
        } else {
            failed += 1;
            if failed <= 15 {
                eprintln!(
                    "MISMATCH #{failed} case={case} op={op_name} url={url:?}\n  rows={rows:?}\n  domains={domains:?}\n  params={params:?} queries={queries:?}\n  typed={typed:?}\n  redirects={redirects:?}\n  rust={rust_out:?}\n  k   ={k_out:?}"
                );
            }
        }
    }

    for (mode, name) in [
        "canonical(None)",
        "canonical(Some)",
        "canonical_with_fragment",
        "canonical_typed(no_frag)",
        "canonical_typed(frag)",
        "canonical_resolved",
        "match_route_names",
        "canonical_entity_key",
        "canonical_entity_key_for_policy",
    ]
    .iter()
    .enumerate()
    {
        println!("mode {name}: {} cases, {} answered", by_mode[mode], answered_by_mode[mode]);
    }
    println!("entity keys returned: {keys}");
    println!("fuzz_declared {matched} matched {failed} failed (total {total}, ok {ok_count}, err {err_count})");
    if failed != 0 {
        std::process::exit(1);
    }
}

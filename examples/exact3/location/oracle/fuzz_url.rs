use exact_location::*;
use std::collections::BTreeMap;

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

fn call_raw(mem: &mut Vec<u32>, op: u32, raw: &[u8], key: &[u8], cfg: &[u8]) -> usize {
    loop {
        let h = k::loc_run(mem, op, raw, key, cfg).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

fn call_iface(mem: &mut Vec<u32>, op: u32, raw: &[u8], cfg: &[u8]) -> usize {
    loop {
        let h = k::loc_call(mem, op, raw, &[], cfg).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

fn k_list(mem: &[u32], p: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut e = if p == 0 { 0 } else { mem[p] as usize };
    while e != 0 {
        out.push((k_text(mem, mem[e + 1] as usize), k_text(mem, mem[e + 2] as usize)));
        e = mem[e] as usize;
    }
    out
}

fn k_wire(mem: &[u32], p: usize) -> Wire {
    let path = k_text(mem, mem[p] as usize);
    let query: BTreeMap<String, String> = k_list(mem, mem[p + 1] as usize).into_iter().collect();
    let c = mem[p + 2] as usize;
    let context = (c != 0).then(|| k_text(mem, c));
    let outlets: BTreeMap<String, String> = k_list(mem, mem[p + 3] as usize).into_iter().collect();
    Wire {
        path,
        query,
        context,
        outlets,
    }
}

const TOKENS: &[&str] = &[
    "", "/", "//", "///", "\\", ".", "..", "a", "b", "home", "index.html",
    "?", "??", "&", "&&", "=", "==", "+", " ", "#", "##", "#/", ":",
    "http://", "https://", "HTTP://", "web+app:", "web+app://", "mailto:", "javascript:", "ftp://",
    "example.com", "example.com:8080", "user:pass@host", "[::1]", "localhost",
    "%", "%0", "%2", "%20", "%2F", "%2f", "%2B", "%2b", "%25", "%3F", "%3D", "%26", "%23",
    "%00", "%0A", "%0a", "%0D", "%1F", "%7F", "%7E", "%7e", "%GG", "%2g", "%C3%A9", "%c3%a9",
    "%C0%AF", "%E0%80%AF", "%ED%A0%80", "%F0%9F%98%80", "%F4%90%80%80", "%80", "%FF",
    "!", "'", "(", ")", "*", "-", "_", "~", ";", "@", "$", ",",
    "\0", "\t", "\n", "\r", "\x0b", "\x1f", "\x7f",
    "café", "日本語", "😀", "\u{2028}", "\u{fffd}", "Å", "ß",
    "_context", "_outlet.side", "_outlet.", "q", "id", "k", "v", "a=1", "q=a+b",
];

const PROTOCOLS: &[&str] = &[
    "", "web+app", "web+app:", "WEB+APP", "http", "https", "x-custom", "a+b-c.d", "1bad",
];

const TEMPLATES: &[&str] = &[
    "", "%s", "/%s", "/open?u=%s", "/open/%s/view", "/open?u=%s&x=%s", "/static", "noslash/%s",
];

const KEYS: &[&str] = &["", "q", "id", "a", "k", "a b", "café", "a=b", "a&b", "%20", "+"];

fn gen_text(rng: &mut Rng, out: &mut String) {
    out.clear();
    let parts = rng.below(9);
    for _ in 0..parts {
        out.push_str(rng.pick(TOKENS));
    }
}

const fn row(
    name: &'static str,
    pattern: &'static str,
    params: &'static [Param<'static>],
    places: &'static [Place<'static>],
    contexts: &'static [&'static str],
    default_context: Option<&'static str>,
    outlets: &'static [&'static str],
    parent: Option<&'static str>,
    presentation: Presentation,
) -> Route<'static> {
    Route {
        name,
        pattern,
        params,
        places,
        contexts,
        default_context,
        outlets,
        parent,
        presentation,
    }
}
const fn param(name: &'static str, kind: Kind<'static>, required: bool) -> Param<'static> {
    Param {
        name,
        kind,
        required,
    }
}

const MAIN: &[Place<'static>] = &[Place::Main];
const MAIN_CONTEXT: &[Place<'static>] = &[Place::Main, Place::Context];

const ROOT_ROWS: &[Route<'static>] = &[row(
    "root",
    "/",
    &[param("q", Kind::Text, false)],
    &[Place::Main, Place::Context, Place::Outlet("side")],
    &["root"],
    None,
    &["side"],
    None,
    Presentation::Column,
)];
const NOTE_ROWS: &[Route<'static>] = &[
    row("notes", "/", &[], MAIN, &[], None, &[], None, Presentation::Column),
    row(
        "note",
        "/notes/:id",
        &[
            param("id", Kind::SafeUint, true),
            param("offset", Kind::SafeInt, false),
        ],
        MAIN,
        &[],
        None,
        &[],
        Some("notes"),
        Presentation::Column,
    ),
    row("newNote", "/compose", &[], MAIN, &[], None, &[], Some("notes"), Presentation::Modal),
];
const SHOP_ROWS: &[Route<'static>] = &[
    row("shop", "/shop", &[], MAIN_CONTEXT, &[], None, &[], None, Presentation::Column),
    row(
        "search",
        "/search",
        &[param("q", Kind::Text, true)],
        MAIN_CONTEXT,
        &[],
        None,
        &[],
        None,
        Presentation::Column,
    ),
    row(
        "category",
        "/categories/:category",
        &[param("category", Kind::Text, true)],
        MAIN_CONTEXT,
        &[],
        None,
        &[],
        None,
        Presentation::Column,
    ),
    row(
        "product",
        "/products/:product",
        &[
            param("product", Kind::Uint, true),
            param("variant", Kind::Uint, false),
        ],
        MAIN,
        &["shop", "search", "category"],
        Some("shop"),
        &[],
        Some("shop"),
        Presentation::Column,
    ),
];
const DESK_ROWS: &[Route<'static>] = &[
    row("workbench", "/workbench", &[], MAIN_CONTEXT, &[], None, &[], None, Presentation::Column),
    row(
        "document",
        "/documents/:document",
        &[
            param("document", Kind::Text, true),
            param("selection", Kind::Uint, false),
            param("preview", Kind::Bool, false),
        ],
        &[Place::Main, Place::Outlet("secondary")],
        &["workbench"],
        None,
        &["secondary", "inspector"],
        None,
        Presentation::Column,
    ),
    row(
        "inspector",
        "/documents/:document/inspect",
        &[
            param("document", Kind::Text, true),
            param("selection", Kind::Uint, false),
        ],
        &[Place::Main, Place::Outlet("inspector")],
        &[],
        None,
        &[],
        Some("document"),
        Presentation::ModalOnPhone,
    ),
    row(
        "theme",
        "/themes/:mode",
        &[
            param("mode", Kind::Enum(&["light", "dark"]), true),
            param("accent", Kind::Enum(&["a b", "x+y"]), false),
        ],
        MAIN,
        &[],
        None,
        &[],
        None,
        Presentation::Column,
    ),
    row(
        "page",
        "/p/:slug",
        &[param("slug", Kind::Text, true)],
        MAIN,
        &[],
        None,
        &[],
        None,
        Presentation::Column,
    ),
];

struct Fixture {
    rows: &'static [Route<'static>],
    pages: &'static [(&'static str, &'static [&'static str])],
    rules: &'static [Redirect<'static>],
}

const fn rule(
    from_pattern: &'static str,
    to_route: &'static str,
    param_map: &'static [(&'static str, &'static str)],
    status: u16,
) -> Redirect<'static> {
    Redirect {
        from_pattern,
        to_route,
        param_map,
        status,
    }
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        rows: ROOT_ROWS,
        pages: &[],
        rules: &[rule("/old", "root", &[], 301)],
    },
    Fixture {
        rows: NOTE_ROWS,
        pages: &[],
        rules: &[
            rule("/n/:old", "note", &[("id", "old")], 301),
            rule("/old-note", "newNote", &[], 302),
        ],
    },
    Fixture {
        rows: SHOP_ROWS,
        pages: &[],
        rules: &[
            rule("/p/:x", "product", &[("product", "x")], 307),
            rule("/c/:old", "category", &[("category", "old")], 308),
        ],
    },
    Fixture {
        rows: DESK_ROWS,
        pages: &[("page", &["about", "faq", "a b"])],
        rules: &[
            rule("/d/:x", "document", &[("document", "x")], 301),
            rule("/t/:x", "theme", &[("mode", "x")], 302),
            rule("/pg/:slug", "page", &[("slug", "slug")], 308),
        ],
    },
];

const RULE_FROM: &[&str] = &[
    "/old", "/old/:id", "/n/:old", "/go/:x/:y", "/notes/:old", "/compose", "/shop", "bad",
    "/:slug", "/Old", "/a//b", "/o/:a/:a", "/", "/p/:x", "/p/about", "/p/zzz", "/:", "/o/:1x",
];
const RULE_MAPS: &[&[(&str, &str)]] = &[
    &[],
    &[("id", "old")],
    &[("id", "id")],
    &[("id", "x")],
    &[("product", "x")],
    &[("document", "x")],
    &[("category", "old")],
    &[("slug", "slug")],
    &[("mode", "x")],
    &[("id", "x"), ("id", "y")],
    &[("id", "absent")],
    &[("absent", "x")],
];
const RULE_STATUS: &[u16] = &[301, 302, 307, 308, 200, 0, 65535];
const RULE_TARGETS: &[&str] = &["missing", "", "Root", "note "];

const VALUES: &[&str] = &[
    "42", "0", "007", "-3", "-0", "+1", "9007199254740991", "9007199254740992",
    "-9007199254740991", "-9007199254740992", "18446744073709551615", "18446744073709551616",
    "true", "false", "True", "light", "dark", "about", "faq", "a%20b", "a+b", "x%2By", "%20",
    "caf%C3%A9", "%2F", "..", ".", "", "x", "%ZZ", "%C0%AF", "new", "1e3", "0x1f", "%31",
];
const DECLARED: &[&str] = &["", "q", "q,id", "a,k,v", "_context", "q,q", "a b", " q"];

fn rows_config(fixture: &Fixture) -> String {
    fixture
        .rows
        .iter()
        .map(|r| {
            let defs = r
                .params
                .iter()
                .map(|d| frames::def(d.name, d.kind, d.required))
                .collect::<Vec<_>>()
                .join(",");
            let places = r
                .places
                .iter()
                .map(|p| match p {
                    Place::Main => "M",
                    Place::Context => "C",
                    Place::Outlet(n) => n,
                })
                .collect::<Vec<_>>()
                .join(",");
            let pages = fixture
                .pages
                .iter()
                .find(|(name, _)| *name == r.name)
                .map(|(_, xs)| format!("|+{}", frames::fields(xs)))
                .unwrap_or_default();
            format!(
                "{}|{}|{defs}|{places}|{}|{}|{}|{}|{}{pages}",
                r.name,
                r.pattern,
                r.contexts.join(","),
                r.default_context.unwrap_or(""),
                r.outlets.join(","),
                r.parent.unwrap_or(""),
                r.presentation as u32
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// A URL built from the grammar of one table: a pattern with values in its
// captures, typed and reserved query pairs, nested locations and a fragment.
fn compose(rng: &mut Rng, fixture: &Fixture, rules: &[Redirect], out: &mut String, depth: usize) {
    let total = fixture.rows.len() + rules.len();
    let pick = rng.below(total);
    let (pattern, params): (&str, &[Param]) = if pick < fixture.rows.len() {
        (fixture.rows[pick].pattern, fixture.rows[pick].params)
    } else {
        (rules[pick - fixture.rows.len()].from_pattern, &[])
    };
    if pattern == "/" || pattern.is_empty() {
        out.push_str(pattern);
    } else {
        for seg in pattern.strip_prefix('/').unwrap_or(pattern).split('/') {
            out.push('/');
            if seg.starts_with(':') {
                out.push_str(rng.pick(VALUES));
            } else if rng.below(16) == 0 {
                out.push_str(rng.pick(TOKENS));
            } else {
                out.push_str(seg);
            }
        }
    }
    if rng.below(10) == 0 {
        out.push('/');
        out.push_str(rng.pick(VALUES));
    }
    let pairs = rng.below(4);
    for i in 0..pairs {
        out.push(if i == 0 { '?' } else { '&' });
        let kind = rng.below(8);
        if kind <= 1 && depth < 2 {
            if kind == 0 {
                out.push_str("_context");
            } else {
                out.push_str("_outlet.");
                out.push_str(rng.pick(&["side", "secondary", "inspector", "", "x"]));
            }
            out.push('=');
            let mut nested = String::new();
            compose(rng, fixture, &[], &mut nested, depth + 1);
            if rng.below(12) == 0 {
                out.push_str(&nested);
            } else {
                out.push_str(&encode_uri_component(&nested));
            }
        } else {
            if kind == 2 || params.is_empty() {
                out.push_str(rng.pick(KEYS));
            } else {
                out.push_str(params[rng.below(params.len())].name);
            }
            if rng.below(16) != 0 {
                out.push('=');
            }
            out.push_str(rng.pick(VALUES));
        }
    }
    if depth == 0 && rng.below(5) == 0 {
        out.push('#');
        out.push_str(rng.pick(TOKENS));
        if rng.below(3) == 0 {
            out.push_str(rng.pick(TOKENS));
        }
    }
}

fn gen_url(rng: &mut Rng, fixture: &Fixture, rules: &[Redirect], out: &mut String) {
    out.clear();
    match rng.below(10) {
        0 => gen_text(rng, out),
        1 => {
            compose(rng, fixture, rules, out, 0);
            let mut at = rng.below(out.len() + 1);
            while !out.is_char_boundary(at) {
                at -= 1;
            }
            out.insert_str(at, rng.pick(TOKENS));
        }
        _ => compose(rng, fixture, rules, out, 0),
    }
}

fn refused(mem: &[u32], e: &Refusal) -> bool {
    mem[2] != 0
        && k_reason(mem[2]) == e.reason
        && k_text(mem, mem[3] as usize) == e.detail
        && k_text(mem, mem[4] as usize) == e.fix
}

fn same_bytes(mem: &[u32], h: usize, r: &Result<Vec<u8>, Refusal>) -> bool {
    match r {
        Ok(s) => mem[2] == 0 && h != 0 && k_bytes(mem, h) == *s,
        Err(e) => refused(mem, e),
    }
}

// The pane-by-pane record the fixed vectors use for a projection.
fn trace(table: &Routes, mut projection: Projection) -> Vec<u8> {
    fn text(out: &mut Vec<u8>, s: &str) {
        out.extend((s.len() as u64).to_le_bytes());
        out.extend(s.as_bytes());
    }
    let mut bytes = Vec::new();
    bytes.extend((projection.modals.len() as u64).to_le_bytes());
    bytes.extend((projection.columns.len() as u64).to_le_bytes());
    while let Some(pane) = projection
        .modals
        .last()
        .or_else(|| projection.columns.last())
    {
        bytes.extend((pane.address.len() as u64).to_le_bytes());
        for part in pane.address.iter().rev() {
            text(&mut bytes, part);
        }
        let n = pane.stack.len();
        bytes.extend((n as u64).to_le_bytes());
        for _ in 0..n {
            let d = projection.active().unwrap().clone();
            assert_eq!(projection.pop(), Some(d.clone()));
            text(&mut bytes, d.route());
            bytes.extend((d.params().len() as u64).to_le_bytes());
            for (k, v) in d.params() {
                text(&mut bytes, k);
                match v {
                    Parameter::Text(s) => {
                        bytes.push(0);
                        text(&mut bytes, s)
                    }
                    Parameter::Uint(n) => {
                        bytes.push(1);
                        bytes.extend(n.to_le_bytes())
                    }
                    Parameter::Bool(b) => bytes.extend([2, *b as u8]),
                    Parameter::SafeUint(n) => {
                        bytes.push(3);
                        bytes.extend(n.to_le_bytes())
                    }
                    Parameter::SafeInt(n) => {
                        bytes.push(4);
                        bytes.extend(n.to_le_bytes())
                    }
                    Parameter::Enum(s) => {
                        bytes.push(5);
                        text(&mut bytes, s)
                    }
                }
            }
            assert!(table.row(d.route()).is_ok());
        }
    }
    bytes
}

// Stored bytes for the restore decoder: the serialization of a location this
// table opens, then changed, cut or extended, or bytes with only a header.
fn gen_stored(rng: &mut Rng, fixture: &Fixture, table: &Routes, text: &mut String, out: &mut Vec<u8>) {
    out.clear();
    for _ in 0..8 {
        text.clear();
        compose(rng, fixture, &[], text, 0);
        if let Ok(bytes) = table.open_with_fragment(text).and_then(|v| v.serialize(table)) {
            out.extend(bytes);
            break;
        }
    }
    if out.is_empty() {
        out.extend_from_slice(rng.pick(&[&b"ELV\x01"[..], b"ELV\x02", b"ELV\x03", b"ELV", b""]));
        let extra = rng.below(40);
        for _ in 0..extra {
            out.push(rng.pick(&[0u8, 1, 2, 4, 5, 0xff, b'r']));
        }
        return;
    }
    match rng.below(8) {
        0 | 1 => {}
        2 => {
            let n = rng.below(out.len() + 1);
            out.truncate(n);
        }
        3 => {
            let extra = 1 + rng.below(9);
            for _ in 0..extra {
                out.push((rng.next() & 0xff) as u8);
            }
        }
        4 => {
            let at = rng.below(out.len());
            out.remove(at);
        }
        5 => {
            let at = rng.below(out.len() + 1);
            out.insert(at, rng.pick(&[0u8, 1, 2, 3, 4, 5, 6, 0x80, 0xff]));
        }
        _ => {
            let changes = 1 + rng.below(3);
            for _ in 0..changes {
                let at = rng.below(out.len());
                out[at] = match rng.below(4) {
                    0 => out[at].wrapping_add(1),
                    1 => out[at].wrapping_sub(1),
                    2 => rng.pick(&[0u8, 1, 2, 3, 4, 5, 6, 0x80, 0xff]),
                    _ => (rng.next() & 0xff) as u8,
                };
            }
        }
    }
}

fn same_text(mem: &[u32], h: usize, r: &Result<String, Refusal>) -> bool {
    match r {
        Ok(s) => mem[2] == 0 && h != 0 && k_text(mem, h) == *s,
        Err(e) => refused(mem, e),
    }
}

fn main() {
    let url_total: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);
    let extra_total: u64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200_000);
    let table_total: u64 = std::env::args()
        .nth(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_300_000);

    let mut mem = vec![0u32; 65536];
    let mut rng = Rng(0x5552_4c5f_4655_5a5a);
    let mut matched: u64 = 0;
    let mut failed: u64 = 0;
    let mut text = String::with_capacity(256);

    for case in 0..url_total {
        gen_text(&mut rng, &mut text);
        let op = (case % 11) as u32;
        let ok = match op {
            0 => {
                let r = url::canonical(&text);
                let h = call_raw(&mut mem, 0, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            1 => {
                let r = fragment_of(&text);
                let h = call_raw(&mut mem, 1, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            2 => {
                let r = encode_fragment(&text);
                let h = call_raw(&mut mem, 2, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            3 => {
                let r = location_of(&text);
                let h = call_raw(&mut mem, 3, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            4 => {
                let proto = rng.pick(PROTOCOLS);
                let tmpl = rng.pick(TEMPLATES);
                let r = protocol_location_of(&text, proto, tmpl);
                let h = call_raw(&mut mem, 4, text.as_bytes(), proto.as_bytes(), tmpl.as_bytes());
                let k_val = if mem[2] == 0 {
                    (h != 0).then(|| k_text(&mem, h))
                } else {
                    None
                };
                mem[2] == 0 && k_val == r
            }
            5 => {
                let r = encode_uri_component(&text);
                let h = call_raw(&mut mem, 5, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            6 => {
                let r = encode_route_segment(&text);
                let h = call_raw(&mut mem, 6, text.as_bytes(), &[], &[]);
                match r {
                    Ok(s) => mem[2] == 0 && k_text(&mem, h) == s,
                    Err(e) => {
                        mem[2] != 0
                            && k_reason(mem[2]) == e.reason
                            && k_text(&mem, mem[3] as usize) == e.detail
                            && k_text(&mem, mem[4] as usize) == e.fix
                    }
                }
            }
            7 => {
                let r = fragment_id(&text);
                let h = call_raw(&mut mem, 7, text.as_bytes(), &[], &[]);
                let k_val = (h != 0).then(|| k_text(&mem, h));
                mem[2] == 0 && k_val == r
            }
            8 => {
                let r = decode_url(&text, false);
                let h = call_raw(&mut mem, 8, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            9 => {
                let r = decode_url(&text, true);
                let h = call_raw(&mut mem, 9, text.as_bytes(), &[], &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
            _ => {
                let key = rng.pick(KEYS);
                let r = search_param_url(&text, key);
                let h = call_raw(&mut mem, 10, text.as_bytes(), key.as_bytes(), &[]);
                mem[2] == 0 && k_text(&mem, h) == r
            }
        };
        if ok {
            matched += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                eprintln!("URL MISMATCH #{failed} case={case} op={op} input={text:?} err_code={}", mem[2]);
            }
        }
    }

    // Wire reader (Query::read, op 67) and ELV binary restore decoder (op 55).
    const ROOT_ROW: &[Route<'static>] = &[
        Route {
            name: "root",
            pattern: "/",
            params: &[Param {
                name: "q",
                kind: Kind::Text,
                required: false,
            }],
            places: &[Place::Main, Place::Context, Place::Outlet("side")],
            contexts: &["root"],
            default_context: None,
            outlets: &["side"],
            parent: None,
            presentation: Presentation::Column,
        },
    ];
    let table = Routes::new(ROOT_ROW).unwrap();
    let cfg = "root|/|q:0:0|M,C,side|root||side||0|";
    let mut raw_bytes = Vec::with_capacity(128);

    for case in 0..extra_total {
        if case % 2 == 0 {
            gen_text(&mut rng, &mut text);
            let r = Query.read(&table, &text);
            let h = call_iface(&mut mem, 67, text.as_bytes(), &[]);
            let ok = match r {
                Ok(w) => { if mem[2] != 0 { false } else { let kw = k_wire(&mem, h); kw.path == w.path && kw.query == w.query && kw.context == w.context && kw.outlets == w.outlets } }
                Err(e) => {
                    mem[2] != 0
                        && k_reason(mem[2]) == e.reason
                        && k_text(&mem, mem[3] as usize) == e.detail
                        && k_text(&mem, mem[4] as usize) == e.fix
                }
            };
            if ok {
                matched += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    eprintln!("WIRE MISMATCH #{failed} case={case} input={text:?} err_code={}", mem[2]);
                }
            }
        } else {
            raw_bytes.clear();
            let header = rng.below(5);
            match header {
                0 => raw_bytes.extend_from_slice(b"ELV\x01"),
                1 => raw_bytes.extend_from_slice(b"ELV\x02"),
                2 => raw_bytes.extend_from_slice(b"ELV\x01\x04\x00\x00\x00\x00\x00\x00\x00root"),
                3 => raw_bytes.extend_from_slice(b"ELV\x02\x04\x00\x00\x00\x00\x00\x00\x00root"),
                _ => {}
            }
            let extra = rng.below(48);
            for _ in 0..extra {
                let b = match rng.below(6) {
                    0 => 0u8,
                    1 => 1u8,
                    2 => rng.below(8) as u8,
                    3 => 0xffu8,
                    _ => (rng.next() & 0xff) as u8,
                };
                raw_bytes.push(b);
            }
            let r = table.restore(&raw_bytes);
            let h = call_iface(&mut mem, 55, &raw_bytes, cfg.as_bytes());
            let ok = match r {
                Ok(_) => mem[2] == 0 && h != 0,
                Err(e) => {
                    mem[2] != 0
                        && k_reason(mem[2]) == e.reason
                        && k_text(&mem, mem[3] as usize) == e.detail
                        && k_text(&mem, mem[4] as usize) == e.fix
                }
            };
            if ok {
                matched += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    eprintln!("RESTORE MISMATCH #{failed} case={case} bytes={raw_bytes:?} err_code={}", mem[2]);
                }
            }
        }
    }

    // Entry points that read a URL or stored bytes against a typed table:
    // web_entry_query (op 12), open and open_with_fragment (13, 14),
    // RedirectTable::resolve and rewrite (23, 24), Routes::unmatched_url (30),
    // serialize (15), restore to a URL and to bytes (16, 17), and project and
    // cold_back at both widths (19 to 22).
    let tables: Vec<Routes> = FIXTURES
        .iter()
        .map(|f| {
            Routes::with_static_pages(
                f.rows,
                f.pages.iter().map(|(name, xs)| {
                    (*name, StaticPages::new(xs.iter().map(|s| s.to_string()).collect()))
                }),
            )
            .unwrap()
        })
        .collect();
    let configs: Vec<String> = FIXTURES.iter().map(rows_config).collect();
    let mut rules: Vec<Redirect<'static>> = Vec::with_capacity(4);
    let mut table_ok: u64 = 0;
    const TABLE_OPS: [u32; 13] = [12, 13, 14, 23, 24, 30, 15, 16, 17, 19, 20, 21, 22];
    let mut answered_by_op = [0u64; TABLE_OPS.len()];
    let mut stored: Vec<u8> = Vec::with_capacity(256);
    let mut redirected: u64 = 0;
    let mut cfg = String::with_capacity(512);
    for case in 0..table_total {
        let which = rng.below(FIXTURES.len());
        let fixture = &FIXTURES[which];
        let table = &tables[which];
        let slot = (case % TABLE_OPS.len() as u64) as usize;
        let op = TABLE_OPS[slot];
        rules.clear();
        if op == 23 || op == 24 {
            if rng.below(2) == 0 {
                let n = 1 + rng.below(fixture.rules.len());
                rules.extend_from_slice(&fixture.rules[..n]);
            }
            let n = rng.below(3);
            for _ in 0..n {
                if rng.below(3) != 0 {
                    rules.push(rng.pick(fixture.rules));
                    continue;
                }
                let to_route = if rng.below(4) == 0 {
                    rng.pick(RULE_TARGETS)
                } else {
                    fixture.rows[rng.below(fixture.rows.len())].name
                };
                rules.push(rule(
                    rng.pick(RULE_FROM),
                    to_route,
                    rng.pick(RULE_MAPS),
                    rng.pick(RULE_STATUS),
                ));
            }
        }
        if op == 16 || op == 17 {
            gen_stored(&mut rng, fixture, table, &mut text, &mut stored);
        } else {
            gen_url(&mut rng, fixture, &rules, &mut text);
        }
        cfg.clear();
        cfg.push_str(&configs[which]);
        cfg.push_str(&frames::redirects(&rules));
        let (ok, answered) = match op {
            12 => {
                let declared = rng.pick(DECLARED);
                let r = web_entry_query(&text, |k| declared.split(',').any(|d| d == k));
                let h = call_raw(&mut mem, 12, text.as_bytes(), declared.as_bytes(), &[]);
                (same_text(&mem, h, &r), r.is_ok())
            }
            13 => {
                let r = table.open(&text).and_then(|v| table.url(&v));
                let h = call_raw(&mut mem, 13, text.as_bytes(), &[], cfg.as_bytes());
                (same_text(&mem, h, &r), r.is_ok())
            }
            14 => {
                let r = table
                    .open_with_fragment(&text)
                    .and_then(|v| table.url_with_fragment(&v));
                let h = call_raw(&mut mem, 14, text.as_bytes(), &[], cfg.as_bytes());
                (same_text(&mem, h, &r), r.is_ok())
            }
            23 => {
                let r = RedirectTable::new(table, &rules).and_then(|t| t.resolve(&text));
                let h = call_raw(&mut mem, 23, text.as_bytes(), &[], cfg.as_bytes());
                let status = r.as_ref().ok().and_then(|x| x.status).map_or(0, u32::from);
                let answered = r.is_ok();
                if status != 0 {
                    redirected += 1;
                }
                let r = r.map(|x| x.url);
                (same_text(&mem, h, &r) && (!answered || mem[8] == status), answered)
            }
            24 => {
                let r = RedirectTable::rewrite(&rules, &text, |name| {
                    table.row(name).map(|r| r.pattern)
                });
                let h = call_raw(&mut mem, 24, text.as_bytes(), &[], cfg.as_bytes());
                let status = r.as_ref().ok().and_then(|x| x.1).map_or(0, u32::from);
                let answered = r.is_ok();
                if status != 0 {
                    redirected += 1;
                }
                let r = r.map(|x| x.0);
                (same_text(&mem, h, &r) && (!answered || mem[8] == status), answered)
            }
            30 => {
                let r = table.unmatched_url(&text);
                let h = call_raw(&mut mem, 30, text.as_bytes(), &[], cfg.as_bytes());
                (same_text(&mem, h, &r), r.is_ok())
            }
            15 => {
                let r = table
                    .open_with_fragment(&text)
                    .and_then(|v| v.serialize(table));
                let h = call_raw(&mut mem, 15, text.as_bytes(), &[], cfg.as_bytes());
                (same_bytes(&mem, h, &r), r.is_ok())
            }
            16 => {
                let r = table
                    .restore(&stored)
                    .and_then(|v| table.url_with_fragment(&v));
                let h = call_raw(&mut mem, 16, &stored, &[], cfg.as_bytes());
                (same_text(&mem, h, &r), r.is_ok())
            }
            17 => {
                let r = table.restore(&stored).and_then(|v| v.serialize(table));
                let h = call_raw(&mut mem, 17, &stored, &[], cfg.as_bytes());
                (same_bytes(&mem, h, &r), r.is_ok())
            }
            _ => {
                let width = if op == 19 || op == 21 { Width::Phone } else { Width::Wide };
                let r = table.open_with_fragment(&text).and_then(|v| {
                    if op >= 21 {
                        table.cold_back(&v, width)
                    } else {
                        table.project(&v, width)
                    }
                });
                let r = r.map(|p| trace(table, p));
                let h = call_raw(&mut mem, op, text.as_bytes(), &[], cfg.as_bytes());
                (same_bytes(&mem, h, &r), r.is_ok())
            }
        };
        if answered {
            table_ok += 1;
            answered_by_op[slot] += 1;
        }
        if ok {
            matched += 1;
        } else {
            failed += 1;
            if failed <= 10 {
                eprintln!(
                    "TABLE MISMATCH #{failed} case={case} op={op} input={text:?} stored={stored:?} config={cfg:?} err_code={} status={}",
                    mem[2], mem[8]
                );
            }
        }
    }

    let total = url_total + extra_total + table_total;
    for (slot, name) in [
        "web_entry_query", "open", "open_with_fragment", "resolve", "rewrite", "unmatched_url",
        "serialize", "restore_url", "restore_bytes", "project_phone", "project_wide",
        "cold_back_phone", "cold_back_wide",
    ]
    .iter()
    .enumerate()
    {
        let cases = table_total / TABLE_OPS.len() as u64
            + u64::from((slot as u64) < table_total % TABLE_OPS.len() as u64);
        println!("table {name}: {cases} cases, {} answered", answered_by_op[slot]);
    }
    println!("redirects taken: {redirected}");
    println!("fuzz_url {matched} matched {failed} failed (total {total}, url {url_total}, wire_elv {extra_total}, table {table_total}, table_ok {table_ok})");
    if failed != 0 {
        std::process::exit(1);
    }
}

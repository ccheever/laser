// Harvest arguments and results at the public boundary of the stock crate.
// The test bodies come from the pin at build time.
use exact_layout::*;
use exact_layout_grid::{auto_repeat_count, GridLineNames as Stock, MAX_GRID_TRACKS};
use std::sync::atomic::{AtomicU32, Ordering};

type Answer<T> = Result<T, &'static str>;

#[derive(Debug)]
struct GridLineNames(u32, Stock);

fn serial() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn bits(line: GridLine) -> u64 {
    match line {
        GridLine::Auto => 0,
        GridLine::Line(n) => 1 << 32 | n as u32 as u64,
        GridLine::Span(n) => 2 << 32 | n as u64,
    }
}

impl Default for GridLineNames {
    fn default() -> Self {
        let id = serial();
        println!("new\t{id}");
        Self(id, Stock::default())
    }
}

impl Clone for GridLineNames {
    fn clone(&self) -> Self {
        let id = serial();
        println!("clone\t{id}\t{}", self.0);
        Self(id, self.1.clone())
    }
}

impl GridLineNames {
    fn split_template(s: &str) -> Answer<(String, Self)> {
        Self::template(s, None)
    }

    fn split_repeated_template(s: &str, copies: usize) -> Answer<(String, Self)> {
        Self::template(s, Some(copies))
    }

    fn template(s: &str, copies: Option<usize>) -> Answer<(String, Self)> {
        let id = serial();
        let result = match copies {
            None => Stock::split_template(s),
            Some(n) => Stock::split_repeated_template(s, n),
        };
        let sizes = match &result {
            Ok((text, _)) => hex(text),
            Err(e) => {
                assert_eq!(*e, "grid-line");
                e.to_string()
            }
        };
        println!(
            "split\t{id}\t{}\t{}\t{}\t{sizes}",
            hex(s),
            copies.is_some(),
            copies.unwrap_or(0)
        );
        result.map(|(text, table)| (text, Self(id, table)))
    }

    fn from_areas(rows: &[&str]) -> Answer<[Self; 2]> {
        let (a, b) = (serial(), serial());
        let result = Stock::from_areas(rows);
        if let Err(e) = result {
            assert_eq!(e, "grid-area");
        }
        let lengths: Vec<_> = rows.iter().map(|s| s.len().to_string()).collect();
        println!(
            "areas\t{a}\t{b}\t{}\t{}\t{}",
            lengths.join(","),
            hex(&rows.concat()),
            result.is_ok()
        );
        result.map(|[x, y]| [Self(a, x), Self(b, y)])
    }

    fn area_tracks(rows: &[&str]) -> [usize; 2] {
        let [a, b] = Stock::area_tracks(rows);
        println!(
            "extent\t{}\t{a}\t{b}",
            hex(rows.first().copied().unwrap_or(""))
        );
        [a, b]
    }

    fn merge(&mut self, other: &Self) {
        self.1.merge(&other.1);
        println!("merge\t{}\t{}", self.0, other.0);
    }

    fn set_explicit_tracks(&mut self, n: usize) {
        self.1.set_explicit_tracks(n);
        println!("set\t{}\t{n}", self.0);
    }

    fn log(
        &self,
        op: u32,
        a: &str,
        b: &str,
        x: i32,
        y: i32,
        tracks: usize,
        flag: bool,
        result: Answer<[GridLine; 2]>,
    ) {
        let (p, q) = match result {
            Ok([p, q]) => (bits(p), bits(q)),
            Err(e) => {
                assert_eq!(e, "grid-line");
                (u64::MAX, u64::MAX)
            }
        };
        println!(
            "query\t{}\t{op}\t{}\t{}\t{x}\t{y}\t{tracks}\t{flag}\t{p}\t{q}",
            self.0,
            hex(a),
            hex(b)
        );
    }

    fn resolve(&self, name: &str) -> Answer<GridLine> {
        let r = self.1.resolve(name);
        self.log(0, name, "", 0, 0, 0, false, r.map(|v| [v, GridLine::Auto]));
        r
    }

    fn resolve_edge(&self, name: &str, end: bool) -> Answer<GridLine> {
        let r = self.1.resolve_edge(name, end);
        self.log(1, name, "", 0, 0, 0, end, r.map(|v| [v, GridLine::Auto]));
        r
    }

    fn resolve_nth(&self, name: &str, nth: i32, n: i32, unknown: bool) -> Answer<GridLine> {
        let r = self.1.resolve_nth(name, nth, n, unknown);
        self.log(
            2,
            name,
            "",
            nth,
            0,
            n as u32 as usize,
            unknown,
            r.map(|v| [v, GridLine::Auto]),
        );
        r
    }

    fn resolve_span_from(
        &self,
        anchor: i32,
        count: i32,
        name: &str,
        forward: bool,
        n: i32,
    ) -> Answer<GridLine> {
        let r = self.1.resolve_span_from(anchor, count, name, forward, n);
        self.log(
            3,
            name,
            "",
            anchor,
            count,
            n as u32 as usize,
            forward,
            r.map(|v| [v, GridLine::Auto]),
        );
        r
    }

    fn resolve_pair(&self, pair: [&str; 2], n: usize, unknown: bool) -> Answer<[GridLine; 2]> {
        let r = self.1.resolve_pair(pair, n, unknown);
        self.log(4, pair[0], pair[1], 0, 0, n, unknown, r);
        r
    }
}

include!(concat!(env!("TRACE_DIR"), "/fixtures.rs"));

fn seeded() {
    for s in [
        "",
        "[]",
        "[a] [b] 1fr",
        "none",
        "x]",
        "x(",
        "x)",
        "\u{2009}[x] éx\u{a0}",
        "repeat(+2, [n n] 1fr [n])",
        "repeat(2,[a] 1fr [a]) [a] 2px",
        "repeat(1, \u{3000}1px )",
        "repeat(2, [a] minmax(3px, 1fr))",
    ] {
        println!("case\tboundary");
        let _ = GridLineNames::split_repeated_template(s, 2);
    }
    println!("case\tmerge");
    let (_, mut a) = GridLineNames::split_template("[x] a b [x] c [x]").unwrap();
    let (_, b) = GridLineNames::split_template("b [x] c [x]").unwrap();
    a.merge(&b);
    a.merge(&b);
    for n in [-5, -4, -1, 1, 2, 3, 4, 5] {
        let _ = a.resolve_nth("x", n, 0, true);
    }
    let mut clone = a.clone();
    clone.set_explicit_tracks(usize::MAX);
    let _ = clone.resolve_nth("unknown", 1, 0, true);
    let _ = a.resolve_nth("unknown", 1, 0, true);
    for rows in [
        &[][..],
        &[""],
        &[". .."],
        &["a a", "a a"],
        &["auto"],
        &["é"],
    ] {
        println!("case\trows");
        GridLineNames::area_tracks(rows);
        let _ = GridLineNames::from_areas(rows);
    }
    println!("case\tlimits");
    let empty = GridLineNames::default();
    for tracks in [i32::MIN, -1, 0, 1, i32::MAX - 1, i32::MAX] {
        for index in [i32::MIN, -1, 0, 1, i32::MAX] {
            let _ = empty.resolve_nth("n", index, tracks, true);
        }
    }
    println!("case\tspan_limits");
    let (_, named) = GridLineNames::split_template("[a] x [b] y [a]").unwrap();
    for (anchor, count, forward, tracks) in [
        (0, 1, true, -1),
        (0, 0, false, 0),
        (2, -1, true, 1),
        (2, 1, true, 2),
        (2, 1, false, 2),
        (4, 1, false, 2),
        (4, 2, false, 2),
        (1, 1, false, 2),
        (i32::MIN, 2, false, 0),
        (i32::MIN, 3, false, 0),
        (-1, 1, true, i32::MAX - 1),
        (1, 1, true, i32::MAX),
        (2, i32::MAX, false, 0),
        (i32::MAX, 1, true, 0),
    ] {
        let _ = named.resolve_span_from(anchor, count, "a", forward, tracks);
    }
    for n in [4095, 4096, 4097] {
        println!("case\ttrack_limit");
        let _ = GridLineNames::split_repeated_template("repeat(auto-fit, 1px)", n);
    }
    let mut seed = 0x5550_f001u32;
    let raw = [
        "auto",
        "0",
        "1",
        "-2",
        "+2",
        "a",
        "a 1",
        "2 a",
        "-1 b",
        "x",
        "span 0",
        "span 2",
        "2 span",
        "span a",
        "b span",
        "span 2 a",
        "span b 2",
        "span 4294967295",
        "4294967296 span",
        "-2147483648",
        "span 1 a b",
        "x-start",
        "SPAN",
        "a b",
        "",
        "span -1 x",
        "span",
        "span 2147483648 x",
        "1\ta",
        "x 3",
        "01",
        "1 auto",
    ];
    for part in 0..8 {
        println!("case\tseed_{part}");
        let (_, table) = GridLineNames::split_repeated_template(
            "[x-start] repeat(3,[a] 1fr [b] 2fr [a]) [x-end]",
            1,
        )
        .unwrap();
        for i in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let v = raw[(seed >> 8) as usize % raw.len()];
            let _ = table.resolve_pair([raw[i], v], (seed >> 20) as usize % 10, seed & 0x8000 != 0);
        }
    }
}

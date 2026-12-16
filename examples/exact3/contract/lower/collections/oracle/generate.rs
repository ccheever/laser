// Fixed-seed comparisons against the pinned private reach-margin body and
// public Exact3 pointer and duplicate-declaration checks.
use cl_ffi as k;
use contract_syntax::{Attr, Expr, Span};
use exact_plan::collection::{invalid_field_pointer, served_graphql_pointer};
const SEED: u64 = 0x116c_778e_39ad_51c3;
const CASES: u32 = 1_000_000;
include!("reach.rs");
include!("index.rs");

struct Stream(u64);
impl Stream {
    fn draw(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn word(&mut self, choices: &[&str]) -> String {
        choices[self.draw(choices.len())].into()
    }
    fn pointer(&mut self, i: u32) -> Vec<u8> {
        let depth = match i % 1024 {
            0 => 127,
            1 => 128,
            2 => 126,
            _ => self.draw(6),
        };
        let mut path = if self.draw(12) == 0 {
            self.word(&["a", "\0", "~"])
        } else {
            String::new()
        };
        for _ in 0..depth {
            path.push('/');
            path.push_str(&self.word(&[
                "id", "text", "errors", "", "0", "12", "~0", "~1", "x", "~01", "~", "~2", "~00",
                "\n", "💡", "é", "a\0b", "a\rb", "a\tb",
            ]));
            if self.draw(12) == 0 {
                path.push_str(&self.draw(10000000).to_string())
            }
        }
        let mut b = path.into_bytes();
        if i % 31 == 0 {
            b.push((i / 31) as u8)
        }
        b
    }
    fn margin(&mut self, i: u32) -> Vec<u8> {
        let mut s = String::new();
        let count = if i % 17 == 0 {
            self.draw(6)
        } else {
            1 + self.draw(2)
        };
        for j in 0..count {
            if j > 0 || self.draw(8) == 0 {
                s.push_str(&self.word(&[
                    " ", " ", " ", "\t", "\r\n", "\u{c}", "\u{b}", "\u{a0}", "", "\0",
                ]));
            }
            s.push_str(&self.word(&["", "", "", "-", "+"]));
            if self.draw(7) == 0 {
                s.push_str(&self.word(&[
                    "",
                    "0",
                    "00",
                    "1.",
                    ".",
                    "1.7976931348623157",
                    "NaN",
                    "-inf",
                    "é",
                ]));
            } else {
                s.push_str(&self.draw(1_000_000).to_string())
            }
            if self.draw(4) == 0 {
                s.push('.');
                s.push_str(&self.draw(1000000).to_string());
            }
            if self.draw(4) == 0 {
                s.push_str(&self.word(&["e", "E-", "e+", "e-"]));
                s.push_str(&self.draw(510).to_string());
            }
            s.push_str(&self.word(&["px", "PX", "%", "pX", "px", "%", "%", "em", "", "px%"]));
        }
        let mut b = s.into_bytes();
        if i % 23 == 0 {
            b.push((i / 23) as u8)
        }
        b
    }
}
fn main() {
    let mut random = Stream(SEED);
    let sample=contract_syntax::parse("type Row = {\n  id: string,\n  text: number,\n  done: bool,\n}\ncollection rows: Row key id origin:\n  order (id)\ncomponent App:\n  view:\n    list virtualized=true height=256 estimated-item-height=32:\n      for r in rows:\n        row height=32:\n          text r.id\n").unwrap();
    let checked = contract_types::check(&sample, contract_lower::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let contract_lower::LoweredPlan::Collection(plan, _) =
        contract_lower::lower_with_collection_port(&checked, &analysis, None).unwrap()
    else {
        panic!()
    };
    let p = plan.plan();
    let shape = plan.declaration().shape;
    let schema: Vec<_> = p
        .type_(shape)
        .fields
        .iter()
        .map(|id| {
            let f = p.field(id);
            (p.str(f.name), p.type_(f.ty).kind as u32)
        })
        .collect();
    let mut a = sample.collections()[0].clone();
    let mut b = a.clone();
    let mut keys = vec![];
    let mut lower = vec![];
    let mut out = vec![];
    let mut counters = [0u32; 5];
    let span = Span::at(1, 1, 1, 0);
    for i in 0..CASES {
        let m = random.margin(i);
        let literal = i % 47 != 0;
        let active = i % 37 != 0;
        let expected = match std::str::from_utf8(&m) {
            Ok(s) => {
                let attr = Attr {
                    name: "reach-margin".into(),
                    value: if literal {
                        Expr::Str(s.into(), span)
                    } else {
                        Expr::Bool(false, span)
                    },
                    span,
                    written: true,
                };
                reference::check(&attr, active)
            }
            Err(_) if !active => 1,
            Err(_) if !literal => 3,
            Err(_) => 5,
        };
        let malformed = Attr {
            name: "reach-margin".into(),
            value: Expr::Str(format!("{}!", String::from_utf8_lossy(&m)), span),
            span,
            written: true,
        };
        let (id, message) = reference::refusal(&malformed, active);
        let want = message.as_bytes();
        let mut dst = [0; 512];
        let n = k::cl_col_refusal(
            if active { 19 } else { 18 },
            false,
            b"reach-margin",
            b"list",
            b"",
            0,
            0,
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..n as usize], want, "refusal {SEED:x} {i}");
        let mut sites = [0; 24];
        let ordinal = i & 1;
        let start = 6 * (2 + ordinal as usize);
        sites[start..start+6].copy_from_slice(&[i, i, 1, 2, 3, 4]);
        let mut detail = [0; 9];
        let mut bytes = [0; 544];
        let packed = (u64::from(ordinal) << 32) | if active { 19 } else { 18 };
        let site = k::cl_col_report(u64::from(i)+1, 0, packed, false, 0, 0, &[], &sites,
            b"reach-marginreach-margin", &[12,24], b"list", b"", &mut dst, &mut detail, &mut bytes).unwrap();
        assert_eq!(site, i+1, "report {SEED:x} {i}");
        assert_eq!(detail[4..], sites[start+1..start+6], "span {SEED:x} {i}");
        assert_eq!(&bytes[detail[0] as usize..detail[1] as usize], id.as_bytes(), "report id {SEED:x} {i}");
        assert_eq!(&bytes[detail[2] as usize..detail[3] as usize], want, "report text {SEED:x} {i}");
        lower.resize(m.len(), 0);
        let got = k::cl_col_reach(&m, literal, active, &mut lower);
        assert_eq!(got, Ok(expected), "reach {SEED:x} {i} {m:?}");
        counters[0] += 1;
        let path = match i % 4096 {
            4 => "/a".repeat(127).into_bytes(),
            5 => "/a".repeat(128).into_bytes(),
            _ => random.pointer(i),
        };
        let valid = std::str::from_utf8(&path);
        let graphql = valid.is_ok_and(served_graphql_pointer);
        assert_eq!(
            k::cl_col_graphql(&path),
            Ok(graphql),
            "graphql {SEED:x} {i} {path:?}"
        );
        counters[1] += 1;
        let fetch = [
            12,
            1,
            0,
            5,
            shape.0,
            0,
            u32::try_from(path.len()).expect("projection exceeds u32"),
        ];
        assert_eq!(
            k::cl_col_served(12, shape.0, 0, &fetch, &path),
            Ok(if graphql { 0 } else { 3 }),
            "fetch {SEED:x} {i} {path:?}"
        );
        counters[2] += 1;

        let mut paths = vec![
            valid.unwrap_or("~").to_owned(),
            String::new(),
            String::new(),
        ];
        if i % 4 == 0 && i % 4096 != 4 {
            paths[1] = paths[0].clone();
        }
        if i % 4 == 1 && i % 4096 != 5 {
            paths[1] = format!("{}/x", paths[0]);
        }
        if i % 4 == 2 {
            paths[2] = random.word(&["/id", "/id/x", "/text", "/~", "/done", "/done/"]);
        }
        let mut text = Vec::new();
        let mut meta = vec![];
        for (j, ((name, kind), ptr)) in schema.iter().zip(&paths).enumerate() {
            let start = text.len();
            text.extend(if j == 0 && valid.is_err() {
                &path[..]
            } else if ptr.is_empty() {
                name.as_bytes()
            } else {
                ptr.as_bytes()
            });
            meta.extend([
                u32::try_from(start).expect("projection exceeds u32"),
                u32::try_from(text.len()).expect("projection exceeds u32"),
                u32::from(!ptr.is_empty()),
                *kind,
            ]);
        }
        let expected = invalid_field_pointer(p, shape, &paths).map_or(0, |slot| {
            u32::try_from(slot).expect("projection exceeds u32") + 1
        });
        keys.resize(text.len() + schema.len(), 0);
        let got = k::cl_col_paths(&text, &meta, &mut keys, &mut [0; 4], &mut [0; 6]);
        assert_eq!(got, Ok(expected), "paths {SEED:x} {i} {text:?} {meta:?}");
        counters[3] += 1;

        a.name = String::from_utf8_lossy(&path).into_owned();
        b.name = String::from_utf8_lossy(&m).into_owned();
        let x = u32::try_from(random.draw(1usize << 32)).unwrap();
        a.span = Span::at(i, x, x, 0);
        b.span = Span::at(i + 1, 2, 4, 0);
        let (e, _) = contract_types::collection_count_error([&a, &b].into_iter()).unwrap();
        let mut row = [0; 9];
        out.resize(e.id.len() + e.message.len(), 0);
        let got = k::cl_check_collection_port(
            &[0, 0, i, x, x, 0, 0, 0, i + 1, 2, 4, 0],
            a.name.as_bytes(),
            b.name.as_bytes(),
            &mut out,
            &mut row,
        );
        assert_eq!(
            got,
            Ok(1),
            "port {SEED:x} {i} {:?} {:?} {x}",
            a.name,
            b.name
        );
        assert_eq!(
            out,
            [e.id.as_bytes(), e.message.as_bytes()].concat(),
            "port {SEED:x} {i} {:?} {:?} {x}",
            a.name,
            b.name
        );
        assert_eq!(
            row,
            [
                0,
                u32::try_from(e.id.len()).expect("projection exceeds u32"),
                u32::try_from(e.id.len()).expect("projection exceeds u32"),
                u32::try_from(out.len()).expect("projection exceeds u32"),
                e.span.source_id,
                e.span.line,
                e.span.col,
                e.span.end_col,
                0
            ],
            "port {SEED:x} {i} {x}"
        );
        counters[4] += 1;
    }
    let (draft, subject) = indexes(&mut random);
    let symbols = symbol_batches(&mut random);
    let bodies = collection_bodies(&mut random);
    let modes = collection_tables(&mut random);
    let attributes = attribute_positions(&mut random);
    println!(
        "seed={SEED:x} attributes={attributes} fields={bodies} coercions={bodies} keys={bodies} lookups={bodies} instructions={bodies} bodies={bodies} modes={modes} symbols={symbols} draft={draft} subject={subject} refusals={CASES} reports={CASES} reach={} graphql={} fetch={} paths={} port={}",
        counters[0], counters[1], counters[2], counters[3], counters[4]
    );
}

// Compare the entire sequence of assigned IDs, including absent and
// duplicate names, with the original Rust HashMap projection.
fn symbol_batches(random: &mut Stream) -> u32 {
    use std::collections::HashMap;
    let mut cases = 0;
    for i in 0..CASES {
        let n = random.draw(11);
        let mut words = String::new();
        let mut ends = Vec::new();
        let mut want = Vec::new();
        let mut intern = HashMap::new();
        for j in 0..n {
            if random.draw(8) == 0 {
                ends.push(u32::MAX);
                want.push(u32::MAX);
                continue;
            }
            let name = match random.draw(7) {
                0 => String::new(),
                1 => "id".into(),
                2 => "€\0é".into(),
                3 => "\n".into(),
                4 => format!("s{}", i % 37),
                _ => format!("f{}", random.draw(j + 1)),
            };
            words.push_str(&name);
            ends.push(words.len() as u32);
            let fresh = intern.len() as u32;
            want.push(*intern.entry(name).or_insert(fresh));
        }
        let mut got = vec![0; n];
        assert_eq!(
            k::cl_col_symbols(words.as_bytes(), &ends, &mut got),
            Ok(0),
            "symbols {SEED:x} {i} {words:?} {ends:?}"
        );
        assert_eq!(got, want, "symbols {SEED:x} {i} {words:?} {ends:?}");
        if let Some((query, fields)) = want.split_last() {
            let at = fields
                .iter()
                .position(|v| v == query)
                .map_or(9, |p| p as u32 + 42);
            assert_eq!(
                k::cl_col_order_field(&got, 42, 9),
                Ok(at),
                "order {SEED:x} {i} {got:?}"
            );
        }
        cases += 1;
    }
    cases
}

// Compare emitted bytes with the original Plan assembler. Include all
// specials in the numeric arm and keep the sign and NaN bits intact.
fn collection_bodies(random: &mut Stream) -> u32 {
    use exact_plan::{asm::Asm, SlotsId};
    let special = [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::from_bits(0x8000000000000001),
    ];
    for i in 0..CASES {
        let v = random.draw(65535) as u32;
        let tag = v % 13;
        let mut types = [i + 1, 3, 0, tag, 0, 0, 0, 7, 0, 0, 0, 8 + i % 2, 1, 0, v];
        if i % 2 == 0 {
            types[14] = 0;
        }
        let expected_key = match tag {
            0 | 4 => 2,
            3 => 3,
            5 => 4,
            12 => 5,
            _ => 6,
        };
        assert_eq!(k::cl_col_key(&types, i + 1, 2, true), Ok(expected_key));
        let mut hit = [0; 3];
        let loan = [i + 1, 2, 0, 1, v, 0, 1, 1, v + i % 2, 0, 0];
        let mut field = [0; 3];
        assert_eq!(
            k::cl_col_shape(
                i + 1,
                4,
                &[v, v + 1],
                &[0, 1],
                &loan,
                &[v + i % 2],
                &mut [0; 4],
                &mut field
            ),
            Ok(2)
        );
        assert_eq!(field, [i % 2, 6 - i % 2, v + i % 2]);
        assert_eq!(
            k::cl_col_coerce(i + 1, 0, i + 1, 0, 1, &loan),
            Ok(2 - i % 2)
        );
        let kind = 7 + v % 3;
        assert_eq!(
            k::cl_col_lookup(
                i + 1,
                v,
                &[1, 1, i % 2, 2],
                &[v, kind, 0, v + 1, 0, 0],
                &mut [0; 15],
                &mut [0; 8],
                &mut hit
            ),
            Ok(1)
        );
        assert_eq!(hit, [kind, i % 2, 0]);
        let mut asm = Asm::new();
        let mut rows = Vec::new();
        let mut edges = Vec::new();
        match i % 4 {
            0 => {
                let bits = special
                    .get((i / 4) as usize)
                    .map(|n| n.to_bits())
                    .unwrap_or(random.0);
                asm.number(f64::from_bits(bits));
                rows.extend([0, 0, 0, bits as u32, (bits >> 32) as u32]);
            }
            1 => {
                asm.load_slot(SlotsId(v));
                rows.extend([7, 0, 0, v, 0]);
            }
            2 => {
                asm.load_local(v as u16);
                rows.extend([7, 0, 0, v, 10]);
            }
            _ => {
                for j in 0..v % 6 {
                    let flag = random.draw(2) != 0;
                    asm.bool(flag);
                    rows.extend([3, 0, 0, u32::from(flag), 0]);
                    edges.push(j);
                }
                asm.list(v % 6);
                rows.extend([5, 0, v % 6, 0, 0]);
            }
        }
        let expected = asm.finish();
        let mut piece = [0; 16];
        let size =
            k::cl_col_instruction(&rows[rows.len() - 5..], i + 1, i, v + 1, 1, &mut piece).unwrap();
        let end = expected.len() - 1;
        let width = if i % 4 == 3 { 5 } else { end };
        assert_eq!(size as usize, width);
        assert_eq!(&piece[..width], &expected[end - width..end]);
        let mut dst = [0; 64];
        let mut receipt = [0; 8];
        let len = k::cl_col_body(&rows, &edges, 1, i, v + 1, 1, &mut dst, &mut receipt).unwrap();
        assert_eq!(len as usize, expected.len(), "body {SEED:x} {i}");
        assert_eq!(&dst[..len as usize], expected, "body {SEED:x} {i}");
        let indexed = [0, len];
        let parts = if i & 1 == 0 { &indexed[..] } else { &[] };
        assert_eq!(
            k::cl_col_commit(&mut receipt, 1, i, &expected, &expected, parts),
            Ok(1)
        );
        assert_eq!(receipt[5], if parts.is_empty() { len } else { 0 });
        assert_eq!(receipt[6], u32::MAX);

        // A live writer can contain fixups from arbitrary expressions.
        let mut writer = Asm::new();
        let label = writer.label();
        writer.jump(label);
        let mut prefix = vec![0; 5];
        let command = match i % 4 {
            0 => {
                writer.bind_local();
                37
            }
            1 => {
                writer.load_local(v as u16);
                38 | (v << 8)
            }
            2 => {
                writer.drop_local();
                39
            }
            _ => {
                writer.call(exact_plan::Stdlib::ToString);
                33
            }
        };
        let mut instruction = [0; 3];
        let effect = k::cl_col_assemble(
            command,
            exact_plan::Stdlib::ToString as u32,
            &mut instruction,
        )
        .unwrap();
        assert_eq!(effect >> 32, u64::from(command == 37));
        prefix.extend_from_slice(&instruction[..effect as u32 as usize]);
        writer.place(label);
        writer.record(exact_plan::TypesId(i));
        let expected = writer.finish();
        prefix[0] = expected[0];
        let mut dst = [0; 16];
        let n = expected.len() as u32;
        let indexed = [0, n];
        let parts = if i & 1 == 0 { &indexed[..] } else { &[] };
        let encoded = k::cl_col_record(
            i,
            &prefix,
            &[prefix.len() as u64 + 1],
            &[1, 0],
            &expected,
            parts,
            &mut dst,
        )
        .unwrap();
        assert_eq!(encoded >> 32, n as u64);
        assert_eq!(encoded as u32, if parts.is_empty() { n } else { 0 });
        assert_eq!(&dst[..n as usize], expected);
    }
    CASES
}

// The original tuple rule uses the longest row, with at least one mode.
// Selection falls back to the row's default at each missing position.
fn collection_tables(random: &mut Stream) -> u32 {
    for i in 0..CASES {
        let counts = [random.draw(5), random.draw(5), random.draw(5)];
        let modes = counts.iter().copied().max().unwrap().max(1);
        let mut tuples = vec![];
        let mut meta = vec![];
        let mut expected = vec![0; 6 * modes];
        for (j, &count) in counts.iter().enumerate() {
            let base = random.draw(1000) as u32;
            let source: Vec<_> = (0..count).map(|_| random.draw(1000) as u32).collect();
            for mode in 0..modes {
                let p = mode * 6 + 2 * j;
                expected[p] = *source.get(mode).unwrap_or(&base);
                expected[p + 1] = u32::from(!source.is_empty());
            }
            tuples.extend(source);
            meta.extend([
                j as u32,
                u32::MAX,
                base,
                random.draw(9) as u32,
                i % 2,
                tuples.len() as u32,
            ]);
        }
        let mut output = vec![0; expected.len()];
        assert_eq!(
            k::cl_col_modes(&meta, &tuples, &mut output),
            Ok(modes as u32)
        );
        assert_eq!(output, expected, "modes {SEED:x} {i}");
    }
    CASES
}

// Compare ordinary first-match lookup and origin's reverse scan on the
// same namespace. The last symbol is the query, even for an empty slice.
fn attribute_positions(random: &mut Stream) -> u32 {
    let mut cases = 0;
    for i in 0..CASES {
        let n = random.draw(32);
        let mut ids: Vec<_> = (0..n).map(|_| random.draw(7) as u32).collect();
        let query = random.draw(9) as u32;
        let first = ids.iter().position(|&id| id == query).unwrap_or(n);
        let last = ids.iter().rposition(|&id| id == query).unwrap_or(n);
        ids.push(query);
        for (reverse, at) in [(false, first), (true, last)] {
            assert_eq!(
                k::cl_col_attribute(&ids, reverse),
                Ok(at as u32 + 1),
                "attribute {SEED:x} {i} {ids:?} reverse={reverse}"
            );
        }
        cases += 1;
    }
    cases
}

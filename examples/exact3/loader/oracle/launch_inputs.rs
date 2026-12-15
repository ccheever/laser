// The loader consumes only LaunchSet.rows. Compare each typed field, including
// the gate and all named argument trees, before resolving a URL.
use exact_plan::{
    asm::Asm,
    builder::PlanBuilder,
    launch_set::{is_readonly_graphql_document, LaunchSet},
    table_id, Opcode as Op, SlotsId, Stdlib, StrId, TypeKind, TypesId, Value,
};
#[path = "adapter/rows.rs"]
mod rows;
mod k {
    include!(concat!(env!("TMPDIR"), "/loader.rs"));
}
#[allow(dead_code)]
#[path = "adapter/projection.rs"]
mod projection;
use provider as provider_k;
mod provider {
    include!(concat!(env!("TMPDIR"), "/provider.rs"));
}
const SEED: u64 = 0x1254_ab38_ee30_f019;
const N: u32 = 1_000_000;
struct Inputs {
    state: u64,
    nav: SlotsId,
    record: TypesId,
    names: [StrId; 4],
}
impl Inputs {
    fn pick(&mut self, n: u32) -> u32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state % n as u64) as u32
    }
    fn expr(&mut self, a: &mut Asm, depth: u32) {
        let choice = self.pick(if depth == 0 { 8 } else { 18 });
        let id = self.names[self.pick(4) as usize];
        match choice {
            0 => {
                a.bool(self.pick(2) != 0);
            }
            1 => {
                a.number(self.pick(11) as f64 - 4.0);
            }
            2 => {
                a.simple(Op::None);
            }
            3 => {
                a.load_slot(self.nav).call(Stdlib::Top).field(1);
            }
            4 => {
                a.load_slot(self.nav)
                    .call(Stdlib::Top)
                    .field(4)
                    .field(self.pick(4) as u16);
            }
            5 => {
                a.load_slot(self.nav)
                    .call(Stdlib::Top)
                    .str(id)
                    .call(Stdlib::SearchParam);
            }
            6 | 7 => {
                a.str(id);
            }
            8 => {
                self.expr(a, depth - 1);
                a.simple(Op::Some);
            }
            9 => {
                self.expr(a, depth - 1);
                a.record(self.record);
            }
            10 | 11 => {
                self.expr(a, depth - 1);
                self.expr(a, depth - 1);
                a.simple(if choice == 10 { Op::Eq } else { Op::Ne });
            }
            12 => {
                self.expr(a, depth - 1);
                a.simple(Op::Not);
            }
            13 => {
                self.expr(a, depth - 1);
                a.bind_local()
                    .load_local(0)
                    .load_local(0)
                    .simple(Op::Eq)
                    .drop_local();
            }
            14 => {
                a.call(Stdlib::PerformanceNow);
            }
            _ => {
                let (no, end) = (a.label(), a.label());
                if choice == 15 {
                    a.bool(self.pick(2) == 0);
                } else {
                    a.load_slot(self.nav)
                        .call(Stdlib::Top)
                        .field(1)
                        .str(id)
                        .simple(Op::Eq);
                }
                a.jump_if_false(no);
                self.expr(a, depth - 1);
                a.jump(end).place(no);
                self.expr(a, depth - 1);
                a.place(end);
            }
        }
    }
}

fn main() {
    let mut b = PlanBuilder::new(0, 1);
    let string = b.primitive(TypeKind::String);
    let unit = b.constant(&Value::Unit);
    let record = b.record("Router", &[("tab", string)]);
    let nav = b.slot("nav", record, unit);
    b.set_router(nav);
    b.route("home", "/", None, false, false);
    let source = b.source("feed", &[string], string);
    b.fetch(
        source,
        "GET",
        "https://a.test/{key}",
        "https://a.test",
        &["key"],
        &[],
        "",
        "",
        "",
    );
    let names = ["", "query", "λ", "home"].map(|v| b.str(v));
    let mut initial = Asm::new();
    initial.str(names[0]);
    let arg = b.code(initial);
    b.resource("news", "feed", &[arg], string, None);
    let mut plan = b.finish().unwrap();
    let mask = table_id::ALL_MASK;
    let data = plan.encode();
    let fixture = include_str!("launch.hex").split_whitespace().collect::<String>();
    assert_eq!(fixture, data.iter().map(|b| format!("{b:02x}")).collect::<String>());
    assert_eq!(LaunchSet::<String>::derive(&plan).rows.len(), 1);
    assert!(exact_plan::Plan::decode(&data[..data.len() - 1]).is_err());
    let (mut scratch, mut p, mut s) = (vec![], vec![], vec![]);
    let mut h = [0; 24 + 3 * table_id::COUNT];
    loop {
        match provider::plan_adapter_decode(
            &data,
            mask as u64,
            (mask >> 64) as u64,
            0,
            b"",
            false,
            &mut scratch,
            &mut h,
            &mut p,
            &mut s,
        )
        .unwrap()
        {
            0 => break,
            36 if h[9] as usize > scratch.len() => scratch.resize(h[9] as usize, 0),
            36 => {
                p.resize(h[10] as usize, 0);
                s.resize(h[11] as usize, 0);
            }
            tag => panic!("fixture {tag}"),
        }
    }
    let mut gen = Inputs {
        state: SEED,
        nav,
        record,
        names,
    };
    let mut docs = 0;
    let mut accepted = 0;
    let mut doc = String::new();
    let words = [
        "\u{feff}",
        "query",
        "mutation",
        "subscription",
        "_",
        "X",
        "y",
        "0",
        "\n",
        "#",
        "\r",
        " ",
        "\t",
        ",",
        "\u{1}",
        "λ",
        "(",
        ")",
        "{",
        "}",
        "[",
        "]",
        "\"",
        "\\",
        "\\\"",
        "\\\"\"\"",
        "\"\"\"",
        "query2",
        "{}",
    ];
    // Append a fresh code loan to the carrier. Its string pool stays in place.
    let start = s.len();
    let arg_cell = h[25 + 3 * table_id::ARGS as usize] as usize;
    let arg_index = plan.resources[0].args.start as usize;
    for i in 0..N {
        doc.clear();
        for _ in 0..gen.pick(28) {
            doc.push_str(words[gen.pick(words.len() as u32) as usize]);
        }
        let expected = is_readonly_graphql_document(&doc);
        let got = k::loader_readonly(doc.as_bytes())
            .unwrap_or_else(|e| panic!("document {i} {doc:?} {e:?}"));
        assert_eq!(expected, got, "document {i} {doc:?}");
        docs += got as u32;
        let mut a = Asm::new();
        gen.expr(&mut a, i % 6);
        let code = a.finish();
        let size = code.len() as u32;
        s.truncate(start);
        s.extend_from_slice(&code);
        h[20] = start as u64 | ((size as u64) << 32);
        p[arg_cell + arg_index] = (size as u64) << 32;
        plan.args[arg_index].expr = exact_plan::Code {
            offset: 0,
            len: size,
        };
        plan.code = code.into();
        let reference = LaunchSet::<String>::derive(&plan);
        let actual = rows::rows(&plan, &h, &p, &s);
        assert_eq!(reference.rows, actual, "program {i} {:?}", plan.code);
        accepted += (!actual.is_empty()) as u32;
    }
    let mut b = PlanBuilder::new(0, 1);
    let home = b.route("home", "/", None, false, false);
    let fallback = b.route("fallback", "/fallback", None, false, false);
    let mut a = Asm::new();
    a.bool(true);
    let predicate = b.code(a);
    b.route_guard(home, predicate, fallback, "nav");
    let digits = b.str("guard-ids");
    let static_id = b.str("@static");
    let mut plan = b.finish().unwrap();
    plan.route_guards[0].resources = digits;
    let mut valid = 0;
    let mut nonempty = 0;
    let options = [
        "0",
        "+0",
        "-0",
        "1",
        "12",
        "4294967295",
        "4294967296",
        "00000000001",
        "++1",
        "",
        "5 ",
        "+",
        "٢",
        "9\0",
    ];
    for i in 0..N {
        let mut ids = String::new();
        for j in 0..gen.pick(12) {
            if j != 0 {
                ids.push(',');
            }
            ids.push_str(options[gen.pick(options.len() as u32) as usize]);
        }
        plan.strings.set(digits.0 as usize, ids.clone());
        let g = &plan.route_guards[0];
        let got = projection::resources(&plan, g);
        assert_eq!(got, plan.route_guard_resources(g), "guards {i} {ids:?}");
        nonempty += (!got.is_empty()) as u32;
        let mut bytes = vec![6, 0, 0, 0, 0];
        let n = gen.pick(8);
        bytes[1] = n as u8;
        for _ in 0..n {
            let item = options[gen.pick(options.len() as u32) as usize];
            bytes.push(2);
            bytes.extend_from_slice(&(item.len() as u32).to_le_bytes());
            bytes.extend_from_slice(item.as_bytes());
        }
        let at = gen.pick(bytes.len() as u32) as usize;
        match gen.pick(8) {
            0 => bytes.truncate(at),
            1 => bytes[at] = gen.pick(256) as u8,
            2 => bytes.push(3),
            3 => bytes[at] = 0xff,
            _ => {}
        }
        plan.routes[0].pages = if i % 7 == 0 { digits } else { static_id };
        plan.routes[0].pages_args = exact_plan::Bytes {
            offset: 0,
            len: bytes.len() as u32,
        };
        plan.data = bytes.into();
        let r = &plan.routes[0];
        let got = projection::pages(&plan, r);
        assert_eq!(got, plan.route_static_pages(r), "pages {i} {:?}", plan.data);
        valid += got.is_some() as u32;
    }
    println!("{{\"seed\":{SEED},\"documents\":{N},\"readonly\":{docs},\"programs\":{N},\"accepted\":{accepted},\"guards\":{N},\"nonempty\":{nonempty},\"pages\":{N},\"valid\":{valid}}}");
}

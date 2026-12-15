use exact_engine_cost::*;
use serde_json::json;

fn medians() {
    // Window marginal fixtures and the sample widths used by seed_ratio and cell.
    let fixture = include_str!("../src/window_tests.rs");
    let input = fixture
        .split("marginal_law(\"input\", [")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let mut cases = vec![
        input
            .split(", ")
            .map(|x| x.parse::<u64>().unwrap())
            .collect(),
        vec![0],
        vec![0, u64::MAX],
        vec![4, 1, 4],
    ];
    let mut seed = 0xc05e5eed_u64;
    for n in [7, 9, 5, 8, 10, 11, 12, 32] {
        cases.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    seed
                })
                .collect(),
        );
    }
    for xs in cases {
        println!("{}", json!(["median", xs, median(xs.clone())]));
    }
}

use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::*;
use std::{cell::RefCell, rc::Rc};

fn record_law(r: f64, b: f64, o: Option<f64>) {
    println!(
        "{}",
        json!([
            "law",
            [r.to_bits(), b.to_bits(), o.map(f64::to_bits)],
            law(r, b, o).err()
        ])
    );
}
fn record_ceiling(n: u64, b: u64) {
    println!("{}", json!(["ceiling", [n, b], ceiling(n, b).err()]));
}
fn record_calibration(n: u64, a: u64, b: u64) {
    println!(
        "{}",
        json!(["calibration", [n, a, b], calibration(n, a, b).err()])
    );
}

fn gates() {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/seeds.inc"));
    for (r, b, o) in [
        (0., 0., None),
        (-1., 0., None),
        (f64::INFINITY, 2., None),
        (1., 1., None),
        (1., f64::NAN, None),
        (2., 1., Some(1.)),
        (1.9, 2., Some(3.)),
        (3. * 1.05, 2., Some(3.)),
        (1.5, 1.25, None),
        (3., 2., Some(f64::INFINITY)),
        (1., 0., Some(1.)),
    ] {
        record_law(r, b, o);
    }
    for (n, b) in [(0, 0), (u64::MAX, u64::MAX), (u64::MAX, 0)] {
        record_ceiling(n, b)
    }
    for (n, a, b) in [
        (0, 0, 0),
        (0, 1, 0),
        (50, 1000, 1020),
        (50, 1020, 1000),
        (50, 1021, 1000),
        (25000, 500000, 500000),
        (25001, 500020, 500020),
        (0, u64::MAX, u64::MAX - 1),
        (u64::MAX, 1, 1),
    ] {
        record_calibration(n, a, b)
    }
    for (s, size, width) in [
        ("", 1., 0.),
        ("a", 13., 0.),
        ("Málaga 🦀", 12., -1.),
        ("日本語", 11., 12.),
        ("abcdef", 10., 15.),
        ("a", 13.1, f32::INFINITY),
        ("a", 11.5, f32::NAN),
        ("ab", 0.1, 0.03),
        ("test", 16., 200.),
    ] {
        let m = Platform::measure(&Font, s, size, width);
        println!(
            "{}",
            json!([
                "font",
                [s, size.to_bits(), width.to_bits()],
                [m.width.to_bits(), m.height.to_bits(), m.baseline.to_bits()]
            ])
        );
    }
    for n in 1..=5 {
        let samples: Vec<_> = (0..n)
            .map(|i| Sample {
                bytes: 99,
                changed: 3,
                reads: 1,
                read_names: vec!["Param:id".into()],
                publications: vec![1, 0, 2],
                phases: (0..(2 + i % 2))
                    .map(|j| {
                        (
                            format!("name{j}"),
                            Cost {
                                instructions: 9 - i + j * 7,
                                ns: i * 3 + j,
                            },
                        )
                    })
                    .collect(),
                ..Default::default()
            })
            .collect();
        let rows: Vec<_> = samples
            .iter()
            .flat_map(|s| {
                std::iter::once(s.phases.len() as u64)
                    .chain(s.phases.iter().flat_map(|(_, c)| [c.instructions, c.ns]))
            })
            .collect();
        println!("{}", json!(["summary", rows, summary(&samples)]));
    }
    for (frames, a, b) in [(true, "", ""), (true, "1", "2"), (false, "a", "a")] {
        let mut l = Sample::default();
        let mut r = l.clone();
        l.url = a.into();
        r.url = b.into();
        if !frames {
            l.frames
                .push((exact_scene::Snapshot::default().tables(), String::new()))
        }
        println!("{}", json!(["same", [frames, a, b], same(&l, &r).err()]));
    }
}

// Observe the Rust drive through its actual Engine calls. Empty unblocked
// takes delimit drains. In-flight probes are recorded separately.
#[derive(Default)]
struct Trace {
    commands: String,
    pending: bool,
    probes: u32,
    bodies: Vec<String>,
    batches: Vec<(u64, Vec<u64>)>,
}
struct Watch(CoreEngine, Rc<RefCell<Trace>>);
impl Watch {
    fn push(&self, c: char) {
        self.1.borrow_mut().commands.push(c)
    }
}
impl Engine for Watch {
    type Capability = <CoreEngine as Engine>::Capability;
    fn info(c: &Self::Capability) -> CapabilityInfo {
        <CoreEngine as Engine>::info(c)
    }
    fn post(&mut self, v: Event) -> Verdict {
        self.push(match &v {
            Event::Press { .. } => 'p',
            Event::Text { .. } => 'e',
            Event::Back => 'b',
            _ => unreachable!(),
        });
        self.0.post(v)
    }
    fn run(&mut self) -> Verdict {
        self.0.run()
    }
    fn sync(&mut self, q: Question) -> Result<Answered, Verdict> {
        if let Question::Find { test_id } = &q {
            self.push(match test_id.as_str() {
                "refresh" => 'f',
                "row-1" => 'r',
                "title" => 't',
                "save" => 's',
                _ => unreachable!(),
            })
        }
        self.0.sync(q)
    }
    fn deliver(&mut self, c: &Self::Capability, r: Reply) -> Verdict {
        if let Reply::Response { body, .. } = &r {
            let s = String::from_utf8(body.clone()).unwrap();
            let edits = s.matches("x\"").count();
            self.push(match (s.starts_with('['), edits) {
                (true, 0) => 'l',
                (true, 1) => 'x',
                (true, _) => 'y',
                (false, 0) => 'i',
                _ => 'j',
            });
            self.1.borrow_mut().bodies.push(s);
        }
        self.0.deliver(c, r)
    }
    fn take_work(&mut self) -> Vec<Work<Self::Capability>> {
        let v = self.0.take_work();
        self.push(if v[0].url.ends_with("/notes") {
            'g'
        } else if v[0].url.ends_with("/refresh") {
            'h'
        } else if v[0].method == "GET" {
            'd'
        } else {
            'm'
        });
        v
    }
    fn take_cancelled(&mut self) -> Vec<Ticket> {
        self.0.take_cancelled()
    }
    fn resize(&mut self, v: Viewport) -> Verdict {
        self.0.resize(v)
    }
    fn acknowledge(&mut self, a: Acknowledgement) -> Verdict {
        self.1.borrow_mut().pending = false;
        self.0.acknowledge(a)
    }
    fn refuse(&mut self, a: Acknowledgement) -> Verdict {
        self.0.refuse(a)
    }
    fn take_revision(&mut self) -> Result<Option<Revision>, String> {
        let r = self.0.take_revision()?;
        let mut obs = self.1.borrow_mut();
        if let Some(r) = &r {
            let mut rows: Vec<_> = r.nodes.iter().map(|n| n.node as u64).collect();
            struct Sides<'a>(&'a Revision, &'a mut Vec<u64>);
            impl exact_scene::Visit for Sides<'_> {
                fn side<R: exact_scene::Side>(&mut self) {
                    let tag = if R::BY_NODE { 1u64 } else { 2 };
                    self.1.extend(
                        R::rows(self.0)
                            .iter()
                            .map(|v| tag << 32 | v.key() as u32 as u64),
                    );
                }
            }
            exact_scene::each_side(&mut Sides(r, &mut rows));
            rows.extend(
                r.removals
                    .iter()
                    .map(|v| ((3 + v.table as u64) << 32) | v.key as u32 as u64),
            );
            obs.batches.push((r.size() as u64, rows));
            obs.pending = true;
        } else if obs.pending {
            obs.probes += 1;
        } else {
            obs.commands.push('v');
        }
        Ok(r)
    }
    fn open(&mut self, s: &str) -> Result<String, Refusal> {
        self.push('o');
        self.0.open(s)
    }
    fn url(&self) -> String {
        self.0.url()
    }
    fn next_turn_index(&self) -> u64 {
        self.push('a');
        self.0.next_turn_index()
    }
    fn turns(&self, from: u64) -> Vec<Turn> {
        self.push('n');
        self.0.turns(from)
    }
}
fn drive() {
    let plan = rows_plan();
    println!("{}", json!(["plan", [], plan]));
    if !cfg!(target_os = "macos") {
        eprintln!("NOT RUN: live measured drives require macOS process counters");
        return;
    }
    let notes = contract::compile_path(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/notes/app.contract"),
    )
    .unwrap();
    let rows = exact_plan::Plan::decode(&plan).unwrap();
    for (is_rows, blocked) in [(false, false), (false, true), (true, false)] {
        for turn in 1..=if is_rows { 4 } else { 7 } {
            let engine = CoreEngine::new(
                if is_rows { &rows } else { &notes },
                7,
                HostInputs {
                    viewport: DEFAULT_VIEWPORT,
                    platform: Box::new(Font),
                    column: exact_core_plan::StyleColumn::Web,
                },
            )
            .unwrap();
            let obs = Rc::new(RefCell::new(Trace::default()));
            let e = Watch(engine, obs.clone());
            let sample = if is_rows {
                rows_run(e, 10, turn)
            } else {
                run_with(e, 10, turn, blocked)
            };
            let t = obs.borrow();
            let phases: Vec<_> = sample.phases.iter().map(|p| &p.0).collect();
            let frames: Vec<_> = sample
                .frames
                .iter()
                .map(|(tbl, url)| {
                    (
                        tbl.sides.texts.values().map(|(_, s)| s).collect::<Vec<_>>(),
                        url,
                    )
                })
                .collect();
            println!(
                "{}",
                json!(["drive",[is_rows,turn,blocked],{
                    "cmd":t.commands,"probes":t.probes,"bodies":t.bodies,"batches":t.batches,"phases":phases,
                    "pub":sample.publications,"frames":frames,"texts":sample.texts,"url":sample.url,
                    "counts":[sample.bytes,sample.changed,sample.revisions,sample.reads,sample.writes,sample.body_bytes],
                    "reads":sample.read_names,"writes":sample.write_names
                }])
            );
        }
    }
}
fn edges() {
    // The first rejected agreement and the halfway rounding bit at 2^63.
    for n in [10199, 10200, 10201] {
        record_calibration(0, 10000, n);
        record_calibration(0, n, 10000);
    }
    for low in [9223372036854776832, 9223372036854776833] {
        record_calibration(0, low, low + 184467440737095552);
    }
    for (s, size, width) in [
        ("a", 8388607., 1.),
        ("a", 8388608., 1.),
        ("a", 8388609., 1.),
        ("a", 16777215., 1.),
        ("a", 16777216., 1.),
        ("a", 16777218., 1.),
        ("", 353.125, -0.),
        ("", -1., 0.),
        ("", -1., -0.),
        ("", 1., 0.),
        ("a", -0., 0.),
        ("a", 0., -0.),
        ("x", f32::NAN, 10.),
        ("a", 16., f32::from_bits(1)),
        ("ab", f32::MAX, 1.),
    ] {
        let m = Platform::measure(&Font, std::hint::black_box(s), size, width);
        println!(
            "{}",
            json!([
                "font",
                [s, size.to_bits(), width.to_bits()],
                [m.width.to_bits(), m.height.to_bits(), m.baseline.to_bits()]
            ])
        );
    }
}
fn main() {
    medians();
    gates();
    edges();
    drive();
}

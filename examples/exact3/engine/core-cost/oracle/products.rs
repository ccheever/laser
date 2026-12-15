// Run the original main functions with a recording implementation of
// each external operation. Full engine smoke tests run separately.
#![allow(dead_code, unused_imports)]
extern crate self as exact_core_engine;
extern crate self as exact_core_layout;
extern crate self as exact_core_plan;
extern crate self as exact_engine_api;
extern crate self as exact_kernel_style;
extern crate self as exact_plan;
extern crate self as exact_scene;
use std::cell::RefCell;
#[derive(Default)]
struct Log {
    steps: String,
    fail: u8,
    plan: String,
    layout: u32,
    viewport: [u32; 3],
    metric: [u32; 3],
}
thread_local! { static LOG: RefCell<Log> = RefCell::default(); }
fn request(n: u8) -> bool {
    LOG.with_borrow_mut(|l| {
        l.steps.push((48 + n) as char);
        l.fail != n
    })
}
pub struct Plan;
impl Plan {
    pub fn decode_admitted<const N: u32>(bytes: &[u8]) -> Result<Self, ()> {
        Self::read(bytes, 1)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, ()> {
        Self::read(bytes, 2)
    }
    fn read(b: &[u8], kind: u8) -> Result<Self, ()> {
        LOG.with_borrow_mut(|l| l.plan = String::from_utf8(b.to_vec()).unwrap());
        request(kind).then_some(Self).ok_or(())
    }
}
pub struct Links {
    pub layout: Option<fn() -> u32>,
    pub data: Option<()>,
}
impl Links {
    pub const fn admitted_tables_mask(self) -> u32 {
        0
    }
    pub const fn selection(self) -> u32 {
        0
    }
}
pub const fn routes(_: &Links) -> bool {
    false
}
pub const fn edits(_: &Links) -> bool {
    false
}
pub fn driver_all_without_inline() -> u32 {
    1
}
pub fn driver_flex_without_inline() -> u32 {
    2
}
pub fn driver_flex_buttons_without_inline() -> u32 {
    3
}
pub fn driver_block_with_inline() -> u32 {
    4
}
pub mod style {
    pub mod metrics {
        pub enum Column {
            Web,
        }
    }
}
pub mod text {
    pub struct Style {
        pub font_size: f32,
    }
    pub struct Run<'a> {
        pub text: &'a str,
        pub style: Style,
    }
    pub struct Measurement<'a> {
        pub runs: &'a [Run<'a>],
    }
}
pub trait StyledPlatform {
    fn measure(&self, r: &text::Measurement<'_>) -> Metrics;
}
pub struct Metrics([u32; 3]);
impl Metrics {
    pub fn new(a: f32, b: f32, c: f32) -> Self {
        Self([a.to_bits(), b.to_bits(), c.to_bits()])
    }
}
pub struct HostInputs {
    pub viewport: Viewport,
    pub platform: Box<dyn StyledPlatform>,
    pub column: style::metrics::Column,
}
pub struct Viewport {
    pub width: f32,
    pub height: f32,
    pub font: f32,
}
pub struct Engine;
pub struct CoreEngine<const A: bool, const B: bool, const C: bool, const D: u32>(usize);
pub struct Work {
    pub capability: (),
}
pub enum Reply {
    Response {
        status: u32,
        headers: Vec<()>,
        body: Vec<u8>,
    },
}
#[derive(PartialEq, Debug)]
pub enum Verdict {
    Accepted,
    Refused,
}
pub struct Acknowledgement(u32, u32, u32);
impl Acknowledgement {
    pub fn new(s: u32, r: u32, g: u32) -> Self {
        Self(s, r, g)
    }
}
#[derive(Clone, Copy)]
pub struct Header {
    pub session: u32,
    pub revision: u32,
    pub generation: u32,
}
pub struct Revision {
    pub header: Header,
}
impl<const A: bool, const B: bool, const C: bool, const D: u32> CoreEngine<A, B, C, D> {
    pub fn product(_: Plan, s: u64, h: HostInputs, links: Links) -> Result<Self, ()> {
        assert_eq!(s, 1);
        let m = h.platform.measure(&text::Measurement {
            runs: &[text::Run {
                text: "α猫",
                style: text::Style {
                    font_size: f32::from_bits(0x407fffff),
                },
            }],
        });
        LOG.with_borrow_mut(|l| {
            l.layout = links.layout.map_or(0, |f| f());
            let v = h.viewport;
            l.viewport = [v.width.to_bits(), v.height.to_bits(), v.font.to_bits()];
            l.metric = m.0;
        });
        request(3).then_some(Self(0)).ok_or(())
    }
    pub fn open(&self, u: &str) -> Result<String, ()> {
        assert_eq!(u, "/");
        Ok(if request(4) { "/" } else { "?" }.into())
    }
    pub fn take_work(&self) -> Vec<Work> {
        if request(5) {
            vec![Work { capability: () }]
        } else {
            vec![]
        }
    }
    pub fn deliver(&self, _: &(), r: Reply) -> Verdict {
        let Reply::Response {
            status,
            headers,
            body,
        } = r;
        assert_eq!(status, 200);
        assert!(headers.is_empty());
        assert_eq!(
            body,
            br#"[{"id":1,"title":"Note 1"},{"id":2,"title":"Note 2"},{"id":3,"title":"Note 3"}]"#
        );
        if request(6) {
            Verdict::Accepted
        } else {
            Verdict::Refused
        }
    }
    pub fn take_revision(&mut self) -> Result<Option<Revision>, ()> {
        self.0 += 1;
        Ok((request(7) && self.0 <= 2).then_some(Revision {
            header: Header {
                session: 1,
                revision: self.0 as u32,
                generation: 3,
            },
        }))
    }
    pub fn acknowledge(&self, a: Acknowledgement) -> Verdict {
        assert_eq!((a.0, a.1, a.2), (1, self.0 as u32, 3));
        if request(8) {
            Verdict::Accepted
        } else {
            Verdict::Refused
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let funcs: [fn(); 7] = [
        hello_core::main,
        hello_core_all::main,
        hello_core_flex::main,
        hello_core_flex_buttons::main,
        hello_core_inline::main,
        rows_core::main,
        notes_core::main,
    ];
    for (i, f) in funcs.into_iter().enumerate() {
        for fail in 0..=8 {
            LOG.with_borrow_mut(|l| {
                *l = Log {
                    fail,
                    ..Default::default()
                }
            });
            let ok = std::panic::catch_unwind(f).is_ok();
            LOG.with_borrow(|l| {
                print!(
                    "{i} {fail} {} {} {} {}",
                    u8::from(ok),
                    l.steps,
                    l.plan,
                    l.layout
                );
                for b in l.viewport.into_iter().chain(l.metric) {
                    print!(" {b}");
                }
                println!();
            });
        }
    }
}

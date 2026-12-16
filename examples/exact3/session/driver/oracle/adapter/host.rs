// A deterministic host for the complete adapter. No driver decisions here.
// The private module is the same file installed in the session crate.
#![allow(dead_code, unused_imports, private_interfaces)]
extern crate self as contract;
extern crate self as contract_syntax;
extern crate self as exact_core_engine;
extern crate self as exact_engine_api;
mod driver;
#[path = "probes.rs"]
mod ses_bindings;
use std::{
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};
static SKIP: AtomicUsize = AtomicUsize::new(0);
static REPLACE: AtomicUsize = AtomicUsize::new(0);
static CHALLENGE: AtomicUsize = AtomicUsize::new(0);
static REACHED: AtomicUsize = AtomicUsize::new(0);
static FLOW: AtomicUsize = AtomicUsize::new(0);
fn main() {
    driver::exercise()
}

mod origin {
    pub mod observed {
        pub fn start_observed_module_collection() {}
    }
}
mod startup {
    pub struct SuitePlan;
}
struct Carrying;
#[derive(Default)]
struct Hosts;
struct Handle;
impl Handle {
    fn join(self) {}
}
enum Started {
    New(Handle),
    Existing,
}
fn identity(_: &Path) -> u64 {
    7
}
fn app_calls() {}
fn start_chosen(
    _: &Path,
    _: &Path,
    cfg: (
        Hosts,
        Option<&startup::SuitePlan>,
        Option<test_faults::Faults>,
        Option<()>,
        driver::CompileMode,
    ),
    _: Carrying,
    _: fn(),
) -> Result<Started, String> {
    if cfg.4 as u32 == 2 {
        Ok(Started::Existing)
    } else {
        Ok(Started::New(Handle))
    }
}
struct Error {
    message: String,
    detail: String,
}
impl Error {
    fn refusal(&self) -> &Self {
        self
    }
}
fn close(_: &Path) -> Result<(), Error> {
    Ok(())
}
fn after_close<T>(
    value: Result<T, String>,
    close: Result<(), String>,
) -> Result<(T, Vec<String>), String> {
    close?;
    Ok((value?, vec![]))
}
type CompileError = String;
struct Compiled;
struct CoreEngine(bool);
impl Compiled {
    fn with_refusal(_: &Path, _: impl FnOnce(CompileError) -> String) -> Result<Self, String> {
        Ok(Self)
    }
    fn verification_with_refusal(
        _: &Path,
        _: impl FnOnce(CompileError) -> String,
    ) -> Result<Self, String> {
        Err("verification".into())
    }
}
impl CoreEngine {
    fn compiled(_: &Compiled, _: u64) -> Result<Self, String> {
        Ok(Self(false))
    }
    fn compiled_for_test(_: &Compiled, _: u64, _: bool) -> Result<Self, String> {
        Ok(Self(true))
    }
    fn own_app_sources(&self) -> Vec<String> {
        if self.0 {
            vec!["feed".into()]
        } else {
            vec![]
        }
    }
}
pub enum LayoutOperand {
    Points(f64),
    BoxMeasure {
        target: String,
        dimension: String,
        offset: Option<f64>,
    },
}
pub enum TapForm {
    Press,
}
#[derive(Default)]
pub struct TestDecl {
    name: String,
    steps: Vec<Step>,
    hosts: Vec<String>,
}
pub enum Step {
    Tap {
        target: String,
        form: TapForm,
        modifiers: Vec<()>,
    },
    Type {
        target: String,
        text: String,
        append: bool,
    },
    Clock {
        arg: String,
    },
    At {
        location: String,
    },
    Resize {
        width: f64,
        height: f64,
    },
    Size {
        width: f64,
        height: f64,
    },
    FailCall {
        source: String,
        span: u32,
    },
    ExpectTree {
        target: String,
        present: bool,
    },
    ExpectText {
        target: String,
        value: String,
    },
    ExpectLayout {
        target: String,
        dimension: String,
        comparison: u32,
        value: LayoutOperand,
        tolerance: Option<f64>,
    },
    ExpectRequest {
        method: String,
        url: String,
        body: Option<String>,
    },
    Empty,
}
impl Step {
    const KINDS: [&'static str; 46] = {
        let mut a = [""; 46];
        a[0] = "tap";
        a[5] = "at";
        a[11] = "fail";
        a[21] = "clock";
        a[28] = "tree";
        a[31] = "layout";
        a[32] = "text";
        a[44] = "request";
        a[45] = "empty";
        a
    };
    fn kind(&self) -> &'static str {
        match self {
            Self::Tap { .. } => "tap",
            Self::At { .. } => "at",
            Self::FailCall { .. } => "fail",
            Self::Clock { .. } => "clock",
            Self::ExpectTree { .. } => "tree",
            Self::ExpectText { .. } => "text",
            Self::ExpectLayout { .. } => "layout",
            Self::ExpectRequest { .. } => "request",
            Self::Empty => "empty",
            _ => unreachable!(),
        }
    }
}
fn tests(_: &str) -> Result<Vec<TestDecl>, String> {
    Ok(vec![TestDecl {
        steps: vec![Step::FailCall {
            source: "other".into(),
            span: 1,
        }],
        ..Default::default()
    }])
}
enum Expr {
    Str(String, ()),
    Other,
}
struct Attr {
    value: Expr,
}
fn parse(_: &str) -> Result<Attr, ()> {
    Ok(Attr {
        value: Expr::Str("Detail".into(), ()),
    })
}
mod authored {
    use super::*;
    pub struct Sources;
    impl Sources {
        pub fn read(_: &Path) -> Result<Self, ()> {
            Ok(Self)
        }
        pub fn contracts(&self) -> [((), (), Option<&str>); 1] {
            [((), (), Some("x"))]
        }
    }
    pub fn test_ids(p: &Attr) -> [((), &Attr); 1] {
        [((), p)]
    }
}
mod request_json {
    pub fn parse_expected(_: Option<&str>) -> Result<Option<()>, String> {
        Ok(None)
    }
    pub fn matches_request(
        _: &str,
        _: &str,
        _: Option<&()>,
        _: &[(String, String, Vec<u8>)],
    ) -> Result<bool, String> {
        Ok(false)
    }
}
struct Viewport {
    width: f32,
    height: f32,
}
const DEFAULT_VIEWPORT: Viewport = Viewport {
    width: 0.,
    height: 0.,
};
enum Question {
    Find { test_id: String },
    Text { node: u32 },
}
enum Answered {
    Node(Option<u32>),
    Texts(Vec<String>),
}
enum Event {
    Press { node: u32 },
    Text { node: u32, text: String },
    Back,
    Clock { by_ms: Option<f64> },
}
enum Verdict {
    Accepted,
}
#[derive(Debug)]
enum Reply {
    Response {},
    Failed {},
    Called(()),
    Durable(()),
}
#[derive(Default, Debug)]
struct Work {
    method: String,
    url: String,
    body: Vec<u8>,
}
struct Call {
    settled: String,
    ticket: u32,
}
mod api {
    use super::*;
    pub enum Until {
        Settled(u32),
    }
    pub enum Op {
        Sync(Question),
        Open(String),
        Resize(Viewport),
        Calls,
        Wait {
            until: Until,
            within_ms: u32,
            host: Option<()>,
        },
        Input(Event),
        TakeWork,
        Layout(Vec<(String, String)>),
    }
    pub enum Answer {
        Opened(Result<(), Error>),
        Verdict(Verdict),
        Answered(Answered),
        Calls(Vec<Call>),
        Work(Vec<Work>),
        Layout(Result<Vec<f64>, String>),
    }
}
mod client {
    use super::{api::*, *};
    use std::cell::Cell;
    #[derive(Default)]
    pub struct Client {
        pub waits: Cell<u32>,
        pub pending: Cell<bool>,
        pub clock: Cell<u64>,
        pub opened: Cell<bool>,
    }
    impl Client {
        pub fn connect(_: &Path) -> Result<Self, String> {
            Ok(Self::default())
        }
        pub fn call(&self, op: Op) -> Result<Answer, Error> {
            Ok(match op {
                Op::Open(_) => {
                    self.opened.set(true);
                    Answer::Opened(Ok(()))
                }
                Op::Calls => Answer::Calls(if self.pending.replace(false) {
                    vec![Call {
                        settled: "outstanding".into(),
                        ticket: 1,
                    }]
                } else {
                    vec![]
                }),
                Op::Wait { within_ms, .. } => {
                    self.waits.set(within_ms);
                    Answer::Calls(vec![])
                }
                Op::Sync(Question::Find { test_id }) => {
                    Answer::Answered(Answered::Node((test_id != "detail").then_some(3)))
                }
                Op::Sync(Question::Text { .. }) => {
                    Answer::Answered(Answered::Texts(vec!["a".into()]))
                }
                Op::Input(Event::Clock { by_ms }) => {
                    self.clock.set(by_ms.unwrap().to_bits());
                    Answer::Verdict(Verdict::Accepted)
                }
                Op::Input(_) | Op::Resize(_) => Answer::Verdict(Verdict::Accepted),
                Op::TakeWork => Answer::Work(vec![Work {
                    method: "GET".into(),
                    url: "/".into(),
                    body: vec![],
                }]),
                Op::Layout(_) => Answer::Layout(Ok(vec![3.])),
            })
        }
    }
}
mod test_faults {
    use super::*;
    use std::{
        cell::{RefCell, RefMut},
        rc::Rc,
    };
    pub struct Failure;
    #[derive(Debug)]
    pub struct Hit {
        pub work: Work,
        pub reply: Reply,
    }
    #[derive(Default)]
    pub struct Table {
        pub hits: Vec<Hit>,
        pub errors: Vec<String>,
        pub carrier_asks: usize,
    }
    impl Table {
        pub fn arm(&mut self, _: &Step) -> bool {
            true
        }
        pub fn unmet(&mut self) -> Vec<String> {
            vec!["unmet".into()]
        }
    }
    #[derive(Default, Clone)]
    pub struct Faults(Rc<RefCell<Table>>);
    impl Faults {
        pub fn lock(&self) -> RefMut<'_, Table> {
            self.0.borrow_mut()
        }
    }
}

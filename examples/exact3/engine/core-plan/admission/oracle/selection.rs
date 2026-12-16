// Compile the pinned private selection module against recording layout providers.
extern crate self as exact_core;
use exact_core_plan::{needs_session, Counts};
use exact_plan::Plan;
use std::cell::Cell;
include!("abi/admission.rs");
pub mod layout_seam {
    pub trait LayoutDriver {}
    impl LayoutDriver for () {}
    pub type ShaperAttachHook = fn(super::Driver) -> Result<super::Driver, String>;
}
type Driver = Box<dyn layout_seam::LayoutDriver>;
type Step = fn(Driver) -> Result<Driver, String>;
#[derive(Clone,Copy)]
struct Grid {
    configure: fn(&Plan, Driver) -> Result<Driver, String>,
}
struct Styles {
    grid: Option<Grid>,
    math: Option<Step>,
    typography: Option<Step>,
}
struct Links {
    layout: Option<fn() -> Driver>,
    styles: Option<&'static Styles>,
    product: Option<()>,
}
#[allow(dead_code)]
mod original {
    include!("selection_impl.rs");
}
thread_local! {
    static TRACE: Cell<u32>=const {Cell::new(0)};
    static FAIL: Cell<u32>=const {Cell::new(0)};
}
fn seen(step: u32) {
    TRACE.set(TRACE.get() * 10 + step)
}
fn measures_typography(plan: &Plan) -> bool {
    seen(6);
    plan.compiler_identity != 0
}
fn make() -> Driver {
    seen(2);
    Box::new(())
}
fn step<const N: u32>(d: Driver) -> Result<Driver, String> {
    seen(N);
    if FAIL.get() == N {
        Err(N.to_string())
    } else {
        Ok(d)
    }
}
fn grid(_: &Plan, d: Driver) -> Result<Driver, String> {
    step::<4>(d)
}

fn main() {
    for bits in 0..256u32 {
        let on = |i: u32| bits & (1 << i) != 0;
        let styles = Box::leak(Box::new(Styles {
            grid: on(3).then_some(Grid { configure: grid }),
            math: on(4).then_some(step::<5>),
            typography: on(5).then_some(step::<7>),
        }));
        let p = Plan {
            compiler_identity: u64::from(on(7)),
            ..Plan::default()
        };
        for fail in [0, 3, 4, 5, 7] {
            let links = Links {
                layout: on(1).then_some(make),
                styles: Some(styles),
                product: on(6).then_some(()),
            };
            TRACE.set(0);
            FAIL.set(fail);
            let driver = original::build_layout_driver(
                &p,
                links,
                on(0).then(|| Box::new(()) as Driver),
                on(2).then_some(step::<3>),
            );
            let end = match driver {
                Ok(Some(_)) => 8,
                Ok(None) => 0,
                Err(e) => {
                    assert_eq!(e, fail.to_string());
                    9
                }
            };
            let mut trace = TRACE.get() * 10 + end;
            // The override moves directly into the first transformation.
            if on(0) {
                let mut place = 10;
                while place <= trace {
                    place *= 10
                }
                trace += place;
            }
            let mut last = 0;
            let mut actual = 0;
            for _ in 0..8 {
                last = ffi::cp_admission_driver(
                    last,
                    last == 0 || last != fail,
                    on(0),
                    on(1),
                    on(2),
                    on(3),
                    on(4),
                    on(5),
                    on(6),
                    on(7),
                )
                .unwrap();
                actual = actual * 10 + last;
                if matches!(last, 0 | 8 | 9) {
                    break;
                }
            }
            assert_eq!(trace, actual, "{bits} {fail}");
            if fail != 0 {
                print!(" ");
            }
            print!("{trace}");
        }
        println!();
    }
    let p = Plan::default();
    for name in [
        "",
        "prop",
        "prop.",
        "prop.text",
        "prop.tex",
        "prop.texts",
        "prop.text.x",
        "prop.😀",
        "opcode",
        "opcode.",
        "opcode.Str",
        "opcode.Return",
        "opcode.Number",
        "opcode.Strx",
        "opcode.Retur",
        "opcode.None",
        "opcode.Send",
        "opcode.FailureMutation",
        "opcode.FailureResource",
        "opcode.FailureMoreResource",
        "opcode.FailureResource.",
        "other.text",
        "command.setRootFontSize",
        "command.setRootFontSize.",
        "hideWindow",
        "setWindowOpacity",
        "exitFullscreen",
        "hideWindow.",
    ] {
        let usage = Counts::from([(name.to_owned(), 0)]);
        let no = needs_session(&p, &usage, |_| false);
        let yes = needs_session(&p, &usage, |_| true);
        let choice = if no {
            1
        } else if yes {
            2
        } else {
            0
        };
        assert_eq!(ffi::cp_admission_usage(name.as_bytes()).unwrap(), choice);
        let hex = name
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        println!("cp_admission_usage(b\"{hex}\")=={choice}");
    }
}

// Additional module at the crate root in a scratch copy. The two original
// modules and every libtest body are compiled without edits.
use super::mode_facts::{axes, effects, pairs};
use crate::plan::Plan;
use std::{cell::RefCell, collections::HashSet, io::Write};
thread_local! {
    static SEEN: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}
fn x(s: impl AsRef<[u8]>) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut out = String::from("x");
    for b in s.as_ref() {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}
fn n(v: impl Into<u32>) -> String {
    format!("n{}", v.into())
}
fn save(name: &str, args: &[String]) {
    let line = format!(
        "{}\tweb_{}\t{}\n",
        std::thread::current().name().unwrap_or("-"),
        name,
        args.join("\t")
    );
    if SEEN.with(|s| s.borrow_mut().insert(line.clone())) {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var_os("MODE_TRACE").unwrap())
            .unwrap();
        file.write_all(line.as_bytes()).unwrap();
    }
}
pub(crate) mod mode {
    use super::*;
    use crate::stock_mode as rust;
    pub(crate) use crate::stock_mode::*;
    pub(crate) fn paint(node: &str, tuple: &str, guard: &str) -> String {
        let r = rust::paint(node, tuple, guard);
        save("modes_paint", &[x(node), x(tuple), x(guard), x(&r)]);
        r
    }
    pub(crate) fn child_runtime(window: bool) -> String {
        let r = rust::child_runtime(window);
        save("modes_child_runtime", &[n(window), x(&r)]);
        r
    }
    pub(crate) fn words(p: &Plan, tuple: u32) -> Vec<String> {
        let r = rust::words(p, tuple);
        save("modes_words", &[x(axes(p)), n(tuple), x(r.join(" "))]);
        r
    }
    pub(crate) fn pin(b: &exact_plan::BindingsRow) -> bool {
        let r = rust::pin(b);
        save("modes_pin", &[n(b.kind as u32), n(b.id), n(r)]);
        r
    }
    pub(crate) fn retained(p: &Plan) -> bool {
        let r = rust::retained(p);
        save(
            "modes_retained",
            &[
                n(rust::changing(p)),
                n(crate::stock_window::enabled(p)),
                n(r),
            ],
        );
        r
    }
}
pub(crate) mod window_mode {
    use super::*;
    pub(crate) use crate::stock_window::*;
    use crate::{census::Census, stock_window as rust};
    pub(crate) fn enabled(p: &Plan) -> bool {
        let r = rust::enabled(p);
        save(
            "modes_enabled",
            &[n(crate::commands::selected(p).window), n(r)],
        );
        r
    }
    pub(crate) fn floating_pins(p: &Plan) -> bool {
        let r = rust::floating_pins(p);
        save(
            "modes_floating",
            &[n(enabled(p)), n(p.axes.len() as u32), n(r)],
        );
        r
    }
    pub(crate) fn varies<T>(p: &Plan, pins: &[T]) -> bool {
        let r = rust::varies(p, pins);
        save(
            "modes_varies",
            &[
                n(enabled(p)),
                n(p.axes.len() as u32),
                n(pins.len() as u32),
                n(r),
            ],
        );
        r
    }
    pub(crate) fn argument(p: &Plan) -> &'static str {
        let r = rust::argument(p);
        save("modes_argument", &[n(enabled(p)), x(r)]);
        r
    }
    pub(crate) fn initial(p: &Plan, runner: &exact_core_engine::DevStyleSnapshot) -> String {
        let r = rust::initial(p, runner);
        save(
            "modes_initial",
            &[n(enabled(p)), x(pairs(runner.modes())), x(&r)],
        );
        r
    }
    pub(crate) fn attribute(words: &str) -> String {
        let r = rust::attribute(words);
        save("modes_attribute", &[x(words), x(&r)]);
        r
    }
    fn policy(p: &Plan) -> u32 {
        let managed = rust::managed_pins(p);
        let simple = p.axes.len() == 1 && !p.facts.development && effects(p) == 0 && !managed;
        save(
            "modes_final",
            &[
                n(p.axes.len() as u32),
                n(p.facts.development),
                n(effects(p)),
                n(managed),
                n(simple),
            ],
        );
        simple as u32
    }
    pub(crate) fn setter(p: &Plan, axis: &str, value: &str) -> String {
        let r = rust::setter(p, axis, value);
        save(
            "modes_setter",
            &[x(axes(p)), n(policy(p)), x(axis), x(value), x(&r)],
        );
        r
    }
    pub(crate) fn runtime(p: &Plan, initial: &str, c: &Census, pins: bool) -> String {
        let r = rust::runtime(p, initial, c, pins);
        save(
            "window_mode_emit",
            &[
                x(axes(p)),
                n(enabled(p)),
                n(policy(p)),
                n(p.facts.dynamic_setter.get()),
                n(pins),
                n(c.fragment.is_some()),
                n(c.development),
                x(initial),
                x(&r),
            ],
        );
        r
    }
    pub(crate) fn bare_script(p: &Plan, tuple: u32, initial: &str) -> String {
        let r = rust::bare_script(p, tuple, initial);
        save(
            "modes_bare_script",
            &[
                x(axes(p)),
                n(tuple),
                x(initial),
                n(crate::control::admission::outside(p)),
                x(&r),
            ],
        );
        r
    }
    pub(crate) fn turn(p: &Plan, source: String, pins: bool) -> Result<String, String> {
        let r = rust::turn(p, source.clone(), pins);
        if let Ok(s) = &r {
            save(
                "modes_turn",
                &[
                    n(enabled(p)),
                    n(policy(p)),
                    n(pins),
                    n(crate::resource::sources::platforms(p)),
                    x(&source),
                    x(s),
                ],
            );
        }
        r
    }
}

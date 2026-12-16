use exact_apple_tool::interactive::{self, HumanSimulator, Selection};
use serde_json::Value;
use std::{
    cell::RefCell,
    collections::BTreeSet,
    fs,
    io::{BufRead, Write},
    path::Path,
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
const DEV_SESSION: &str = "dev-interactive";
thread_local! {
    static INPUT:RefCell<String>=RefCell::default();
    static OUTPUT:RefCell<Vec<u8>>=RefCell::default();
}
mod io {
    use super::*;
    pub struct Out;
    impl Write for Out {
        fn write(&mut self, d: &[u8]) -> std::io::Result<usize> {
            OUTPUT.with(|s| s.borrow_mut().extend_from_slice(d));
            Ok(d.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    pub fn stderr() -> Out {
        Out
    }
    pub struct In;
    pub fn stdin() -> In {
        In
    }
    impl In {
        pub fn lock(&self) -> std::io::Cursor<Vec<u8>> {
            let text = INPUT.with(|s| s.borrow().clone());
            std::io::Cursor::new(if text == "error" {
                vec![255]
            } else {
                text.into_bytes()
            })
        }
    }
}
struct TerminalGuard;
impl TerminalGuard {
    fn suspend<T>(&mut self, f: impl FnOnce() -> T) -> T {
        f()
    }
}
mod old {
    use super::*;
    include!("old_sim.rs");
    include!("sim_entry.rs");
}
mod new {
    use super::*;
    include!("new_sim.rs");
    include!("sim_entry.rs");
    pub fn selected(
        devices: &[HumanSimulator],
        query: Option<&str>,
        ids: &BTreeSet<String>,
        last: Option<&str>,
        sort: bool,
    ) -> (u32, Vec<HumanSimulator>, String) {
        rank(devices, query, ids, last, sort)
    }
}
fn main() {
    let mut count = 0;
    let devices: Vec<_> = [
        ("A", "iPhone 17", "Booted", "18-1"),
        ("B", "iPhone 17 Pro", "Booted", "17-1-2"),
        ("C", "Tablet", "Shutdown", "19-0"),
        ("D", "π", "Shutdown", "20"),
    ]
    .iter()
    .map(|(id, name, state, v)| HumanSimulator {
        udid: id.to_string(),
        name: name.to_string(),
        state: state.to_string(),
        runtime: format!("com.apple.CoreSimulator.SimRuntime.iOS-{v}"),
        device_type: String::new(),
    })
    .collect();
    let installed = BTreeSet::from(["B".to_string()]);
    if let Some(arm) = std::env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..10000 {
            let s = if arm == "k" {
                new::selected(&devices, None, &installed, Some("A"), false)
                    .1
                    .remove(0)
            } else {
                let Selection::Chosen { device, .. } =
                    interactive::select_simulator(&devices, None, &installed, Some("A"))
                else {
                    panic!()
                };
                device
            };
            sum += std::hint::black_box(s).name.len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    for doc in [
        "{}",
        "[]",
        "null",
        r#"{"id":"abc"}"#,
        r#"{"app":{"id":"β"},"id":"foo"}"#,
        r#"{"id":"ok","app":{"id":null}}"#,
        r#"{"id":"ok","app":[]}"#,
        r#"{"app":{"sub":1},"id":"ok"}"#,
        r#"{"app":{"id":"\u0061"},"app":{"id":"b"}}"#,
        r#"{"id":7}"#,
        r#"{"id":""}"#,
        "{",
    ] {
        fs::write(root.join("app.json"), doc).unwrap();
        assert_eq!(old::bundle(root), new::bundle(root), "{doc}");
        count += 1;
    }
    for n in 0..=devices.len() {
        let list = &devices[..n];
        assert_eq!(old::ambiguous(list), new::ambiguous(list));
        count += 1;
        for last in [None, Some("A"), Some("C"), Some("missing")] {
            for query in [
                None,
                Some("A"),
                Some("17"),
                Some("π"),
                Some("Phone"),
                Some(" iPhone 17 "),
                Some("xx"),
                Some(""),
                Some("B"),
            ] {
                for ids in [&installed, &BTreeSet::new()] {
                    let expected = match interactive::select_simulator(list, query, ids, last) {
                        Selection::Chosen { device, .. } => (0, vec![device], String::new()),
                        Selection::Ambiguous(all) => (1, all, String::new()),
                        Selection::NotFound(s) => (2, Vec::new(), s),
                    };
                    assert_eq!(expected, new::selected(list, query, ids, last, false));
                    count += 1
                }
            }
            assert_eq!(
                interactive::sort_candidates(list, last),
                new::selected(list, None, &installed, last, true).1
            );
            count += 1;
            for value in [
                "",
                "error",
                "\n",
                "q",
                "Q",
                " q \n",
                "💚",
                "0",
                "1",
                "-1",
                "+2",
                "02",
                "3",
                "4",
                "5",
                "1.0",
                "  2\u{a0}\n",
                "18446744073709551615",
                "18446744073709551616",
                "-0",
                "+",
                "0x2",
                "00",
                "٣",
            ] {
                assert_eq!(
                    old::pick(list, last, value),
                    new::pick(list, last, value),
                    "{n} {last:?} {value:?}"
                );
                count += 1
            }
        }
    }
    println!("{count}");
}

// The same Page and two engine methods from the pin face the installed
// adapter. The two providers record whether either was called unnecessarily.
mod ce_bindings {
    include!("abi/data.rs");
}
mod exact_plan {
    pub mod page {
        // PAGE
    }
}
use exact_plan::page::Page;
use std::cell::Cell;
mod exact_core_plan {
    pub mod host_facts {
        use super::super::*;
        pub fn reads_window(p: &Plan, r: &bool, change: Option<(Page, Page)>) -> bool {
            p.reads.set(p.reads.get() + 1);
            assert!(change.is_some());
            *r
        }
    }
}
#[derive(Debug, PartialEq, Copy, Clone)]
enum Verdict {
    Accepted,
    CommitRefused,
}
impl Verdict {
    const ALL: [Self; 16] = {
        let mut a = [Self::Accepted; 16];
        a[15] = Self::CommitRefused;
        a
    };
}
#[derive(Default, Debug, PartialEq)]
struct Facts {
    window_page: Option<Page>,
}
struct Host {
    facts: Option<Box<Facts>>,
}
struct Plan {
    resources: [bool; 2],
    reads: Cell<u32>,
}
#[derive(Debug, PartialEq)]
struct Session {
    result: Result<bool, ()>,
    calls: Vec<Page>,
}
impl Session {
    fn set_window_page(&mut self, p: Page) -> Result<bool, ()> {
        self.calls.push(p);
        self.result
    }
}
struct Status(u32);
impl Status {
    fn changed(&mut self, routed: bool) {
        assert!(!routed);
        self.0 += 1;
    }
}
struct View {
    status: Status,
}
struct Engine<const K: bool> {
    host: Host,
    plan: Plan,
    session: Option<Session>,
    view: View,
}
impl Engine<false> {
    // ORIGINAL
}
impl Engine<true> {
    // INSTALLED
}
// COMPLETION
fn engine<const K: bool>(page: Option<Page>, outcome: u32) -> Engine<K> {
    Engine {
        host: Host {
            facts: page.map(|p| {
                Box::new(Facts {
                    window_page: Some(p),
                })
            }),
        },
        plan: Plan {
            resources: [false, outcome == 1],
            reads: Cell::new(0),
        },
        session: (outcome > 1).then_some(Session {
            calls: vec![],
            result: match outcome {
                2 => Ok(false),
                3 => Ok(true),
                _ => Err(()),
            },
        }),
        view: View { status: Status(0) },
    }
}
fn main() {
    let mut cases = 0;
    for bits in 0..=u16::MAX {
        let page = (bits % 17 != 0).then(|| Page::from_bits(u32::from(bits) * 65537));
        let focused = bits & 4 != 0;
        let kept = bits & 8 != 0;
        let restores = if bits & 32 == 0 {
            bits
        } else {
            bits.wrapping_add(1)
        };
        for outcome in 0..5 {
            let mut stock = engine::<false>(page, outcome);
            let mut adapter = engine::<true>(page, outcome);
            for focus_only in [false, false, true] {
                let (want, got) = if focus_only {
                    (
                        stock.set_window_focus(!focused),
                        adapter.set_window_focus(!focused),
                    )
                } else {
                    (
                        stock.set_window_page(focused, kept, restores),
                        adapter.set_window_page(focused, kept, restores),
                    )
                };
                assert_eq!(want, got);
                assert_eq!(stock.host.facts, adapter.host.facts);
                assert_eq!(stock.view.status.0, adapter.view.status.0);
                assert_eq!(stock.session, adapter.session);
                assert_eq!(stock.plan.reads, adapter.plan.reads);
                cases += 1;
            }
        }
    }
    println!("{cases}");
}

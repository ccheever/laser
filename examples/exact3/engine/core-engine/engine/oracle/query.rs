#![allow(dead_code)]
use std::cell::Cell;

#[derive(PartialEq)]
enum Verdict { Idle, Accepted, Ended, AppRefused }
enum Question {
    Find { test_id: String },
    Text { node: u32 },
    Sources,
    Site { node: u32 },
    SetToken { name: String, value: String },
}
enum Answered { Node(Option<u32>), Texts(Vec<u32>), Site(u32) }

#[derive(Clone, Copy)]
struct Loan<'a> { bits: u32, order: &'a Cell<u64> }
impl Loan<'_> {
    fn effect(&self, n: u64) {
        self.order.set(self.order.get() * 16 + n);
    }
    fn target(&self, test_id: &str) -> Option<u32> {
        self.effect(2);
        assert_eq!(test_id, "β");
        (self.bits & 8 != 0).then_some(19)
    }
    fn reader(&self) -> Self { self.effect(3); *self }
    fn core(&self) -> Self { self.effect(4); *self }
    fn number(&self, id: u32) -> Option<u32> {
        self.effect(5);
        assert_eq!(id, 19);
        (self.bits & 16 != 0).then_some(31)
    }
    fn resolve(&self, _: &Self, node: u32) -> Option<u32> {
        self.effect(6);
        assert_eq!(node, 31);
        (self.bits & 8 != 0).then_some(19)
    }
    fn site(&self, _: Self, id: u32) -> Option<(u32, Site)> {
        self.effect(7);
        assert_eq!(id, 19);
        (self.bits & 16 != 0).then_some((0, Site { declaration: 23 }))
    }
}

struct Site { declaration: u32 }
mod sites {
    pub struct DevelopmentSites<'a>(pub super::Loan<'a>);
    impl DevelopmentSites<'_> {
        pub fn sources(&self) -> Vec<u32> { self.0.effect(8); vec![32] }
        pub fn node_site(&mut self, decl: u32) -> Option<u32> {
            self.0.effect(9);
            assert_eq!(decl, 23);
            (self.0.bits & 32 != 0).then_some(33)
        }
    }
}

struct Inspect<'a> { dev: Option<()>, sites: Option<sites::DevelopmentSites<'a>> }
struct View<'a> { numbers: Loan<'a>, sites: Loan<'a> }
struct Probe<'a> {
    inspect: Inspect<'a>,
    view: View<'a>,
    session: Option<Loan<'a>>,
    pending: bool,
}

impl Probe<'_> {
    fn run(&mut self) -> Verdict {
        self.view.numbers.effect(1);
        if std::mem::take(&mut self.pending) { Verdict::Accepted } else { Verdict::Idle }
    }
    fn drain(&mut self) { while self.run() != Verdict::Idle {} }
    fn texts(&self, node: u32) -> Result<Vec<u32>, Verdict> {
        self.view.numbers.effect(10);
        assert_eq!(node, 31);
        if self.view.numbers.bits & 8 == 0 { Err(Verdict::AppRefused) } else { Ok(vec![34]) }
    }
    fn dev_sources(&self) -> Vec<u32> { self.view.numbers.effect(11); vec![35] }
    fn dev_site(&self, node: u32) -> Option<u32> {
        self.view.numbers.effect(12);
        assert_eq!(node, 31);
        (self.view.numbers.bits & 8 != 0).then_some(36)
    }
    fn edit_design_token(&mut self, name: String, value: String) -> Result<Answered, Verdict> {
        self.view.numbers.effect(13);
        assert_eq!((name.as_str(), value.as_str()), ("β", "∅"));
        Ok(Answered::Texts(vec![37]))
    }
    // SYNC
}

fn main() {
    let std = cfg!(not(exact_core_no_std));
    let dev = cfg!(all(feature = "development", not(exact_core_product)));
    for bits in 0..128 {
        for tag in 0..5 {
            let order = Cell::new(0);
            let loan = Loan { bits, order: &order };
            let mut probe = Probe {
                inspect: Inspect {
                    dev: (bits & 2 != 0).then_some(()),
                    sites: (bits & 4 != 0).then_some(sites::DevelopmentSites(loan)),
                },
                view: View { numbers: loan, sites: loan },
                session: (bits & 1 != 0).then_some(loan),
                pending: bits & 64 != 0,
            };
            let request = match tag {
                0 => Question::Find { test_id: "β".into() },
                1 => Question::Text { node: 31 },
                2 => Question::Sources,
                3 => Question::Site { node: 31 },
                _ => Question::SetToken { name: "β".into(), value: "∅".into() },
            };
            let result = match probe.sync(request) {
                Ok(Answered::Node(v)) => v.unwrap_or(1),
                Ok(Answered::Texts(v)) if v.is_empty() => 2,
                Ok(Answered::Texts(v)) => { assert_eq!(v.len(), 1); v[0] }
                Ok(Answered::Site(id)) => id,
                Err(Verdict::Ended) => 3,
                Err(Verdict::AppRefused) => 4,
                _ => unreachable!(),
            };
            println!("[{},{},{bits},{tag},{result},{}]", std as u8, dev as u8, order.get());
        }
    }
}

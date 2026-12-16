// Joining the original selection body with a projected node supplies only
// the same literal, binding and handler lookups used on a lowered plan.
mod kw {
    include!("grow.rs");
    pub mod k {
        pub use crate::k::web_preview_admit;
    }
    pub fn observed(_: &str) {}
    pub fn table<'a>(values: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
        let mut data = Vec::new();
        let mut ends = Vec::new();
        for s in values {
            data.extend_from_slice(s.as_bytes());
            ends.push(data.len() as u32);
        }
        (data, ends)
    }
}
mod frame {
    use super::{url_origin, BTreeSet};
    pub struct Plan<'a> {
        pub partition: bool,
        pub kind: u8,
        pub src: &'a str,
        pub sandbox: Option<&'a str>,
    }
    pub struct NodesRow {
        pub handlers: Vec<u8>,
    }
    enum PropId {
        Partition,
        Src,
        Sandbox,
    }
    enum EventKind {
        Load,
        Message,
        Other,
    }
    struct Handler {
        event: EventKind,
    }
    impl Plan<'_> {
        fn handler(&self, id: &u8) -> Handler {
            Handler {
                event: match id {
                    0 => EventKind::Load,
                    1 => EventKind::Message,
                    _ => EventKind::Other,
                },
            }
        }
    }
    mod props {
        use super::{Plan, PropId};
        pub fn binding(plan: &Plan, _: usize, prop: PropId) -> Option<()> {
            match prop {
                PropId::Partition => plan.partition,
                PropId::Src => plan.kind != 0,
                _ => false,
            }
            .then_some(())
        }
    }
    fn value<'a>(plan: &'a Plan, _: &NodesRow, prop: PropId) -> Option<&'a str> {
        match prop {
            PropId::Src => (plan.kind == 2).then_some(plan.src),
            PropId::Sandbox => plan.sandbox,
            _ => None,
        }
    }
    include!("original_frame.rs");
    mod adapter {
        use super::*;
        include!("adapter_frame.rs");
    }
    pub fn trial(
        p: &Plan,
        n: &NodesRow,
        standalone: bool,
        declared: bool,
        results: &mut super::Results,
    ) {
        let set = declared
            .then(|| BTreeSet::from(["https://a".to_owned(), "http://localhost".to_owned()]));
        let rows = set.as_ref().map(|s| s.iter().cloned().collect());
        let expected = frame_origin(p, 0, n, set.as_ref(), standalone);
        let actual = adapter::frame_origin(p, 0, n, rows.as_ref(), standalone);
        let bad = expected.is_err();
        results.compare(
            || {
                format!(
                    "{} {} {:?} {:?} {:?} {standalone} {declared}",
                    p.partition, p.kind, p.src, p.sandbox, n.handlers
                )
            },
            expected,
            actual,
            bad,
        );
    }
}

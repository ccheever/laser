use super::*;
mod exact_plan {
    #[derive(PartialEq)]
    pub enum EventKind {
        Navigate,
        Other,
    }
    #[derive(Clone, Copy)]
    pub struct SlotsId(pub u32);
}
struct Handler {
    event: exact_plan::EventKind,
}
struct Slot {
    owner: Option<()>,
    persist: bool,
}
#[derive(Default)]
struct Replies {
    sites: Vec<usize>,
}
#[derive(Default)]
struct Facts {
    replies: Replies,
    development: bool,
}
#[derive(Default)]
struct Plan {
    routes: Vec<bool>,
    router: Option<exact_plan::SlotsId>,
    handlers: Vec<Handler>,
    resources: Vec<()>,
    mutations: Vec<()>,
    timers: Vec<()>,
    slots: Vec<Slot>,
    clock: bool,
    resources_slots: Vec<()>,
    writable: Vec<u32>,
    facts: Facts,
    failed: bool,
}
fn is_static_pages_route(_: &Plan, r: &bool) -> bool {
    *r
}
mod active {
    pub(super) fn writable(p: &super::Plan) -> &[u32] {
        &p.writable
    }
}
mod admission {
    pub mod clock {
        pub(crate) fn enabled(p: &super::super::Plan) -> bool {
            p.clock
        }
    }
}
mod resource {
    pub(super) fn slots(p: &super::Plan) -> &[()] {
        &p.resources_slots
    }
}
mod exact_core_engine {
    pub struct DevStyleSnapshot;
}
mod regions {
    use super::*;
    pub(super) fn selection(
        _: &Plan,
        _: &exact_core_engine::DevStyleSnapshot,
    ) -> std::collections::BTreeMap<u32, usize> {
        Default::default()
    }
}
#[derive(Clone)]
struct Diagnostic {
    message: String,
}
mod projection {
    pub(super) fn unsupported(message: String) -> super::Diagnostic {
        super::Diagnostic { message }
    }
}
mod markup {
    use super::*;
    pub type Content = u32;
    pub(super) fn settled_content(_: &Plan, _: usize, _: &str) -> Result<Option<Content>, String> {
        Ok(Some(1))
    }
    pub(super) fn content(p: &Plan, _: usize) -> Result<Option<Content>, String> {
        if p.failed {
            Err("content".into())
        } else {
            Ok(Some(2))
        }
    }
    pub mod row {
        use super::*;
        pub struct Bake(pub Diagnostic);
        impl Bake {
            pub fn deferred_refusal(&self, _: usize) -> Option<&Diagnostic> {
                Some(&self.0)
            }
        }
    }
}
mod census {
    pub struct Census {
        pub row_markup: Option<super::markup::row::Bake>,
        pub development: bool,
        pub recorded: bool,
    }
    impl Census {
        pub fn refuse(&mut self, _: String, _: String) {
            self.recorded = true
        }
    }
}
include!(env!("STATIC_SOURCE"));
pub(super) fn exercise(counts: &mut Counts) {
    for mask in 0..1024 {
        let [a, b, c, d, e, f, g, h, j, z] = bits(mask);
        let flags: Vec<_> = bits(mask)[..8].iter().map(|&x| x as u8).collect();
        let mut p = Plan {
            routes: bits(mask)[..8].to_vec(),
            ..Plan::default()
        };
        check!(counts, web_pages_any(&flags), has_static_pages(&p));
        p.router = a.then_some(exact_plan::SlotsId(0));
        p.routes = vec![b];
        p.handlers = (0..c as usize)
            .map(|_| Handler {
                event: exact_plan::EventKind::Other,
            })
            .collect();
        p.resources = vec![(); d as usize];
        p.mutations = vec![(); e as usize];
        p.timers = vec![(); f as usize];
        p.clock = g;
        p.resources_slots = vec![(); h as usize];
        p.slots = vec![
            Slot {
                owner: None,
                persist: false,
            },
            Slot {
                owner: (j && z).then_some(()),
                persist: j && !z,
            },
        ];
        check!(
            counts,
            web_pages_scalar(a, b, c, d, e, f, g, h, &[0, j as u8]),
            is_scalar_session(&p)
        );
        p.router = Some(exact_plan::SlotsId(0));
        p.writable = vec![0; c as usize];
        p.routes = vec![e];
        p.handlers = (0..d as usize)
            .map(|_| Handler {
                event: exact_plan::EventKind::Navigate,
            })
            .collect();
        check!(
            counts,
            web_pages_arms(a, b, c, d, e),
            live_route_arms(&p, &exact_core_engine::DevStyleSnapshot, a, b).is_some()
        );
        p.facts.replies.sites = vec![0; b as usize];
        p.facts.development = d;
        let mut census = census::Census {
            row_markup: e.then(|| {
                markup::row::Bake(Diagnostic {
                    message: "deferred".into(),
                })
            }),
            development: d,
            recorded: false,
        };
        let content = if a {
            project_node_markup(&p, 0, "", c, census.row_markup.as_ref())
                .map(|x| x.unwrap_or(0))
                .unwrap_or(3)
        } else {
            p.failed = f;
            live_node_markup(&p, 0, &mut census)
                .map(|x| x.unwrap_or(if census.recorded { 4 } else { 0 }))
                .unwrap_or(5)
        };
        check!(counts, web_pages_markup(a, b, c, d, e, f), content);
    }
}

// Supply independent sibling facts for routes and windows that the lane
// fixtures do not select. The arm emitter and view declaration are verbatim.
#![allow(dead_code)]
extern crate self as exact_plan;
include!("view.rs");
mod observe;
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RegionsId(u32);
#[derive(Clone, Copy)]
pub struct ArmsId(u32);
#[derive(Clone, Copy)]
pub enum RegionKind {
    When,
    Match,
    Each,
}
pub struct Arm {
    region: RegionsId,
}
mod list_window {
    #[derive(Clone, Copy)]
    pub struct Window {
        pub row_root: u32,
        pub item_only_key: bool,
    }
    #[derive(Default)]
    pub struct Windows(pub bool);
    impl Windows {
        pub fn include_lazy(&mut self, _: Window) {
            self.0 = true
        }
    }
}
mod census {
    use super::*;
    #[derive(Default)]
    pub struct Census {
        pub view_functions: ViewFunctions,
        pub data_regions: bool,
        pub route_selectors: std::collections::BTreeMap<(String, String), String>,
        pub list_windows: list_window::Windows,
    }
}
mod expr {
    use super::*;
    #[derive(Clone, Default)]
    pub struct Scope {
        pub flat: bool,
        pub instances: bool,
        pub qualified_keys: bool,
    }
    impl Scope {
        pub fn uses_route_frames(&self, _: &plan::Plan) -> bool {
            true
        }
        pub fn only_item_frame(&self, t: RegionsId) -> bool {
            t.0 == 1
        }
        pub fn in_region_scope(&self, r: RegionsId) -> bool {
            r.0 == 1
        }
        pub fn with(&self, _: Option<String>, _: Option<String>, _: bool) -> Self {
            self.clone()
        }
        pub fn in_region(self, _: u32) -> Self {
            self
        }
    }
}
mod plan {
    use super::*;
    #[derive(Default)]
    pub struct Facts {
        pub outer_item_reads:
            std::cell::RefCell<std::collections::BTreeSet<(RegionsId, RegionsId)>>,
        pub tx_split: bool,
        pub release_single_session: bool,
    }
    pub struct Local {
        pub owner: Option<ArmsId>,
    }
    #[derive(Default)]
    pub struct Plan {
        pub facts: Facts,
        pub slots: Vec<Local>,
        pub derives: Vec<Local>,
    }
    impl Plan {
        pub fn arm(&self, a: ArmsId) -> Arm {
            Arm {
                region: RegionsId(a.0),
            }
        }
    }
}
mod route_scroll {
    use super::*;
    pub fn entry_tabs(_: &plan::Plan, _: RegionsId) -> Option<Option<RegionsId>> {
        Some(Some(RegionsId(1)))
    }
}
mod shapes {
    use super::*;
    pub fn environment(_: &plan::Plan, _: &expr::Scope) -> Vec<String> {
        vec!["items".into(), "indices".into()]
    }
    pub fn capture(_: &plan::Plan, _: &expr::Scope) -> String {
        ",[items,indices]".into()
    }
}
mod regions {
    use super::*;
    pub fn route_test(_: &plan::Plan, _: usize) -> Option<&'static str> {
        Some("shop")
    }
    pub mod data_split {
        use super::*;
        pub fn tab_panel_active_expr(
            _: &plan::Plan,
            _: RegionsId,
            _: &expr::Scope,
            _: bool,
        ) -> Option<String> {
            Some("active".into())
        }
    }
}
#[path = "view-arms.rs"]
mod arms;
#[derive(Clone, Copy)]
enum Printer {
    Px,
    Length,
    Percent,
    Number,
    Other,
}
fn style(printer: Printer, prop: &str, value: &str) -> String {
    include!("style.rs")
}
mod layout { include!("def-cases.rs"); }
fn main() {
    layout::run();
    let last=u32::MAX as usize;
    for base in [last-3,last-2,last-1,last,last+1,(1usize<<45)+7] {
        for kind in [RegionKind::Each,RegionKind::Match,RegionKind::When] {
            let scope=expr::Scope::default();
            let mut census=census::Census::default();
            census.view_functions.base=base as usize;
            census.data_regions=true;
            let mut branches=vec![(Some("x".to_string()),scope.clone())];
            if !matches!(kind,RegionKind::Each) {
                branches.push((Some("y".to_string()),scope.clone()));
            }
            arms::emit(&plan::Plan::default(),&mut census,&scope,7,kind,"s",
                |_|Ok("v.id".to_string()),"v",None,&branches,None).unwrap();
        }
    }
    for n in 0..4 {
        for total in 0..5 {
            curried(total, n);
            for caller_action_idx in [0, 11] {
                forwarded(total, n, caller_action_idx);
            }
        }
    }
    for flat in [false, true] {
        for filled in [false, true] {
            for base in [0, u32::MAX as usize, 1usize<<32, (1usize<<45)+13] { slot_case(filled, flat, base).unwrap(); }
        }
    }
    for (i, printer) in [
        Printer::Px,
        Printer::Length,
        Printer::Percent,
        Printer::Number,
    ]
    .into_iter()
    .enumerate()
    {
        for value in ["0", "$p[1]", "2+δ"] {
            observe::record(
                20,
                &[1, 1 + i as u32, 0, 0, 1],
                &["left", value],
                &style(printer, "left", value),
            );
        }
    }
    for scenario in 0..8 {
        let mut plan = plan::Plan::default();
        let local = plan::Local {
            owner: Some(ArmsId(1)),
        };
        match scenario {
            1 => plan.slots.push(local),
            2 => plan.derives.push(local),
            3 => {
                plan.facts
                    .outer_item_reads
                    .borrow_mut()
                    .insert((RegionsId(1), RegionsId(7)));
            }
            4 => plan.facts.tx_split = true,
            6 => plan.facts.release_single_session = true,
            7 => plan.slots.push(plan::Local{owner:Some(ArmsId(0))}),
            _ => (),
        }
        for kind in [RegionKind::Each, RegionKind::When] {
            for index in [None, Some("i")] {
                let scope = expr::Scope {
                    flat: true,
                    instances: true,
                    qualified_keys: true,
                };
                let mut census = census::Census::default();
                census.data_regions = true;
                let lazy = (scenario == 5 && matches!(kind, RegionKind::Each)).then_some(
                    list_window::Window {
                        row_root: 61,
                        item_only_key: true,
                    },
                );
                let arms = vec![(Some("expr".into()), scope.clone())];
                arms::emit(
                    &plan,
                    &mut census,
                    &scope,
                    7,
                    kind,
                    "s",
                    |_| Ok("v.id".into()),
                    "v",
                    index,
                    &arms,
                    lazy,
                )
                .unwrap();
            }
        }
    }
}

struct Frame {
    slot_arm: Option<u32>,
}
fn slot_case(filled: bool, flat: bool, base: usize) -> Result<(), String> {
    let frame = Frame {
        slot_arm: filled.then_some(2),
    };
    let uf = Some(&frame);
    let plan = &plan::Plan::default();
    let scope = &expr::Scope {
        flat,
        instances: true,
        qualified_keys: true,
    };
    let census = &mut census::Census::default();
    let split = false;
    census.view_functions.base=base;
    let factory = "_c1";
    let has_slot = true;
    let mut call_args = vec!["k+':u7'".to_owned()];
    let emit_body = |_: &plan::Plan,
                     _: u32,
                     _: &mut census::Census,
                     _: &expr::Scope,
                     _: bool|
     -> Result<String, String> { Ok("fill".to_owned()) };
    let result = (|| -> Result<String, String> { include!("slot.rs") })()?;
    let mut fields = vec![if filled { "fill" } else { "" }];
    let answer = if let Some(body) = census.view_functions.bodies.first() {
        fields.extend(["items", "indices"]);
        format!("1{:010}{body}{result}", body.len())
    } else {
        format!("0{result}")
    };
    observe::record(
        23,
        &[1, 7, 0, 0, 0, 1, filled as u32, flat as u32 | (((base>>32) as u32)<<1), base as u32, 0, 0],
        &fields,
        &answer,
    );
    Ok(())
}
fn curried(total_params: usize, curried_count: usize) {
    let curried_vals = vec!["v".to_owned(); curried_count];
    let call_body = "call();".to_owned();
    let out = include!("curry.rs");
    let mut fields = vec!["call();"];
    fields.extend(vec!["v"; curried_count]);
    observe::record(21, &[total_params as u32, 0, 0], &fields, &out);
}

// Keep the real saturating subtraction, passed identifiers and wrapper
// construction. Supply only the lowered argument values and caller index.
fn forwarded(total_params: usize, curried_count: usize, caller_action_idx: u32) {
    let mut fields = vec![""];
    fields.extend_from_slice(&["a", "b", "c"][..curried_count]);
    let curried_vals: Vec<String> = fields[1..].iter().map(|v| v.to_string()).collect();
    let result = include!("forward.rs");
    observe::record(21, &[total_params as u32, 1, caller_action_idx], &fields, &result);
}

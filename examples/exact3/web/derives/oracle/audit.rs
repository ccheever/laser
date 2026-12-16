// Project resolved sites into the private sensitive/first_sensitive_field
// bodies. A non-string finite value is distinct from an absent binding.
use std::collections::BTreeSet;
enum NodeType {
    TextInput = 3,
}
enum PropId {
    Type,
    Autocomplete,
}
mod exact_plan {
    pub struct ResourcesId(pub u32);
    pub struct NodesRow {
        pub node_type: u8,
        pub parent: (),
        pub arm: (),
        pub values: [Option<Option<&'static str>>; 2],
    }
}
struct Plan {
    nodes: Vec<exact_plan::NodesRow>,
    paged: bool,
}
impl Plan {
    fn new(plan: &Plan) -> &Plan {
        plan
    }
    fn pagination(&self, id: exact_plan::ResourcesId) -> Option<u32> {
        self.paged.then_some(id.0)
    }
}
mod projection {
    pub mod nodes {
        pub fn plan_element(
            _: &crate::Plan,
            node: &crate::exact_plan::NodesRow,
        ) -> Result<(&'static str, ()), ()> {
            Ok((
                match node.node_type {
                    1 => "input",
                    2 => "select",
                    _ => "div",
                },
                (),
            ))
        }
    }
}
mod props {
    use super::*;
    pub struct Binding {
        pub expr: Option<&'static str>,
    }
    pub struct Scope {
        pub finite_items: bool,
    }
    pub fn site_scope(_: &Plan, _: (), _: ()) -> Scope {
        Scope {
            finite_items: false,
        }
    }
    pub fn binding(plan: &Plan, site: usize, id: PropId) -> Option<Binding> {
        plan.nodes[site].values[id as usize].map(|expr| Binding { expr })
    }
}
mod expr {
    pub struct Value(Option<&'static str>);
    impl Value {
        pub fn as_str(&self) -> Option<&str> {
            self.0
        }
    }
    pub fn finite(
        _: &super::Plan,
        value: Option<&'static str>,
        scope: &super::props::Scope,
        accept: &mut dyn FnMut(Value) -> Result<String, String>,
    ) -> Result<String, String> {
        assert!(scope.finite_items);
        accept(Value(value))
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn csv(data: &[usize]) -> String {
    data.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}
fn main() {
    for list in [
        vec!["Z", "", "İ-transaction-amounpasswordzCC-\t"],
        vec!["z", "c", "b", "a", "c", "a", ""],
        vec!["a", "aa", "a\0", "é", "e", "a"],
        vec!["a", "b", "c", "d"],
        (0..65).map(|i| ["z", "é", "e", "", "e\0", "ab", "a"][i%7]).collect(),
    ] {
        let mut text = String::new();
        let mut spans = Vec::new();
        for s in &list {
            spans.extend([text.len(), s.len()]);
            text += s;
        }
        let indices = list
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|s| list.iter().position(|v| v == s).unwrap() as u8)
            .collect::<Vec<_>>();
        println!(
            "order\t{}\t{}\t{}",
            hex(text.as_bytes()),
            csv(&spans),
            hex(&indices)
        );
    }
    for (kinds, facts) in [
        (vec![1], vec![(0, 2, "")]),
        (vec![2], vec![(0, 2, "")]),
        (vec![2], vec![(0, 3, "")]),
        (
            vec![0, 1, 2, 3],
            vec![(0, 3, ""), (2, 3, ""), (1, 0, "PASSWORD"), (3, 2, "")],
        ),
        (vec![2, 1], vec![(0, 0, "password"), (1, 1, "off")]),
        (vec![1, 3], vec![(0, 0, "text"), (1, 1, "username")]),
        (vec![1], vec![(0, 1, "section-a TRANSACTION-amount")]),
        (vec![1, 3], vec![(0, 1, "transaction-amounts"), (1, 1, "x\tTransaction-Currency")]),
    ] {
        let mut plan = Plan {
            nodes: kinds
                .iter()
                .map(|&node_type| exact_plan::NodesRow {
                    node_type,
                    parent: (),
                    arm: (),
                    values: [None, None],
                })
                .collect(),
            paged: false,
        };
        let mut text = String::new();
        let mut rows = vec![];
        for (site, prop, s) in facts {
            rows.extend([site, prop, text.len(), s.len()]);
            text += s;
            plan.nodes[site].values[prop % 2] = Some((prop < 2).then_some(s));
        }
        let first = first_sensitive_field(&plan).unwrap_or(kinds.len());
        let marks = plan
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| sensitive(&plan, i, n) as u8)
            .collect::<Vec<_>>();
        println!(
            "sensitive\t{}\t{}\t{}\t{first}\t{}",
            hex(&kinds),
            csv(&rows),
            hex(text.as_bytes()),
            hex(&marks)
        );
    }
    for id in [0, 12, u32::MAX] {
        for paged in [false, true] {
            let value = resource_input(
                &Plan {
                    nodes: vec![],
                    paged,
                },
                id,
            );
            println!("resource\t8\t{id}\t{paged}\t{}", hex(value.as_bytes()));
        }
        for (wire, op) in [
            (43, Opcode::PendingResource),
            (44, Opcode::PendingMutation),
            (45, Opcode::FailedResource),
            (50, Opcode::FailureResource),
            (51, Opcode::FailedMutation),
            (52, Opcode::FailureMutation),
        ] {
            println!(
                "resource\t{wire}\t{id}\tfalse\t{}",
                hex(field(op, id).as_bytes())
            );
        }
    }
}
enum Opcode {
    PendingResource,
    PendingMutation,
    FailedResource,
    FailedMutation,
    FailureResource,
    FailureMutation,
}

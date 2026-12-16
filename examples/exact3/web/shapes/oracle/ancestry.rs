// The original in_list method is included verbatim. Only the plan accessors
// are stubbed. Encode the same plan with the production adapter.
use super::bridge;
#[derive(Clone, Copy)]
struct Id(u32);
use Id as NodesId;
use Id as ArmsId;
#[derive(Clone, Copy, PartialEq)]
enum Opcode {
    LoadSlot,
    LoadItem,
    Field,
    Call,
    Return,
    Other,
}
enum Stdlib {
    Stack = 93,
}
enum NodeType {
    List = 44,
}
#[derive(Clone, Copy)]
struct Instruction {
    op: Opcode,
    args: [u64; 3],
}
mod exact_plan {
    pub(super) use super::Id as TypesId;
    #[derive(Clone, Copy, PartialEq)]
    pub enum RegionKind {
        Each = 35,
        Other = 39,
    }
    pub mod bytecode {
        pub(super) use super::super::Instruction;
        pub(in super::super) fn instructions(
            code: &[Instruction],
        ) -> impl Iterator<Item = Result<Instruction, ()>> + '_ {
            code.iter().copied().map(Ok)
        }
    }
}
use exact_plan::RegionKind;
#[derive(Clone, Copy)]
struct Node {
    node_type: u8,
    parent: Option<Id>,
    arm: Option<Id>,
}
struct Region {
    kind: RegionKind,
    parent: Option<Id>,
    arm: Option<Id>,
    subject: usize,
}
struct Arm {
    region: Id,
}
struct Range {
    start: u32,
    len: u32,
}
impl Range {
    fn iter(&self) -> impl Iterator<Item = Id> {
        (self.start..self.start + self.len).map(Id)
    }
}
struct Ty {
    fields: Range,
    elem: Option<Id>,
}
struct FieldRow {
    name: &'static str,
    ty: Id,
}
struct Plan {
    router: Option<Id>,
    regions: Vec<Region>,
    types: Vec<Ty>,
    fields: Vec<FieldRow>,
    nodes: Vec<Node>,
    arms: Vec<Arm>,
    code: Vec<Vec<Instruction>>,
    slot: FieldRow,
}
impl Plan {
    fn node(&self, id: Id) -> &Node {
        &self.nodes[id.0 as usize]
    }
    fn arm(&self, id: Id) -> &Arm {
        &self.arms[id.0 as usize]
    }
    fn region(&self, id: Id) -> &Region {
        &self.regions[id.0 as usize]
    }
    fn slot(&self, _: Id) -> &FieldRow {
        &self.slot
    }
    fn type_(&self, id: Id) -> &Ty {
        &self.types[id.0 as usize]
    }
    fn field(&self, id: Id) -> &FieldRow {
        &self.fields[id.0 as usize]
    }
    fn str(&self, name: &'static str) -> &'static str {
        name
    }
    fn code(&self, i: usize) -> &[Instruction] {
        &self.code[i]
    }
}
include!("stock-list.rs");
include!("list-facts.rs");

pub fn compare(record: bool, i: usize) {
    use Opcode::*;
    let mode = i % 32;
    let router = 1 + (i / 32 % 305) as u32;
    let slot = router as u64;
    let inst = |op, x| Instruction {
        op,
        args: [x, 0, 0],
    };
    let each = |subject, arm| Region {
        kind: RegionKind::Each,
        parent: None,
        arm,
        subject,
    };
    let mut plan = Plan {
        router: Some(Id(router)),
        nodes: vec![
            Node {
                node_type: 3,
                parent: None,
                arm: Some(Id(2)),
            },
            Node {
                node_type: 4,
                parent: Some(Id(0)),
                arm: None,
            },
        ],
        arms: vec![
            Arm { region: Id(2) },
            Arm { region: Id(0) },
            Arm { region: Id(1) },
        ],
        regions: vec![each(0, Some(Id(0))), each(1, Some(Id(1))), each(2, None)],
        types: vec![
            Ty {
                fields: Range { start: 1, len: 1 },
                elem: None,
            },
            Ty {
                fields: Range { start: 0, len: 0 },
                elem: Some(Id(2)),
            },
            Ty {
                fields: Range { start: 0, len: 1 },
                elem: None,
            },
        ],
        fields: vec![
            FieldRow {
                name: "stack",
                ty: Id(1),
            },
            FieldRow {
                name: "tabs",
                ty: Id(1),
            },
        ],
        slot: FieldRow {
            name: "router",
            ty: Id(0),
        },
        code: vec![
            vec![inst(LoadItem, 0), inst(Field, 0), inst(Return, 0)],
            vec![inst(LoadItem, 0), inst(Field, 0), inst(Return, 0)],
            vec![inst(LoadSlot, slot), inst(Field, 0), inst(Return, 0)],
        ],
    };
    let mut parent = Some(Id(1));
    let mut arm = None;
    match mode {
        1 => plan.nodes[0].node_type = 44,
        2 => plan.router = None,
        3 => plan.code[2].clear(),
        4 => plan.code[2].push(inst(Return, 0)),
        5 => plan.code[2][2] = inst(Other, 0),
        6 => plan.code[2][0] = inst(LoadSlot, slot + 1),
        7 => plan.code[2][0] = inst(LoadSlot, slot + 0x100000000),
        8 => plan.code[1][0] = inst(LoadItem, 0x100000000),
        9 => plan.code[0][1] = inst(Field, 0x100000000),
        10 => plan.code[1][0] = inst(LoadItem, 2),
        11 => plan.code[1][0] = inst(LoadItem, 1),
        12 => plan.code[1][1] = inst(Call, 93),
        13 => plan.code[2][1] = inst(Call, 93),
        14 => plan.code[2][1] = inst(Call, 92),
        15 => {
            plan.code[2][1] = inst(Call, 93);
            parent = None;
            arm = Some(Id(0));
        }
        16 => plan.code[0][1] = inst(Field, 1),
        17 => plan.fields[0].name = "stacks",
        18 => plan.fields[1].name = "tabs!",
        19 => plan.fields[1].name = "taba",
        20 => plan.types[1].elem = None,
        21 => plan.regions[0].kind = RegionKind::Other,
        22 => {
            plan.regions[0].kind = RegionKind::Other;
            plan.code[1][0] = inst(LoadItem, 1);
        }
        23 => {
            parent = None;
            arm = Some(Id(2));
        }
        24 => parent = None,
        25 => {
            plan.nodes[1].arm = Some(Id(0));
            plan.nodes[1].node_type = 44;
        }
        26 => plan.code[1][0] = inst(Other, 0),
        27 => plan.code[2][1] = inst(Other, 0),
        28 => plan.fields[0].name = "staak",
        29 => plan.code[2][0] = inst(LoadItem, 0),
        30 => plan.code[2][1] = inst(Call, 93 + 0x100000000),
        _ => (),
    }
    if i >= 64 {
        let seed = (i as u32).wrapping_mul(2654435761);
        let region = (seed % 3) as usize;
        if seed & 8 != 0 {
            plan.regions[region].kind = RegionKind::Other;
        }
        if seed & 16 != 0 && !plan.code[region].is_empty() {
            plan.code[region][0] = inst(LoadItem, (seed >> 9) as u64 % 4);
        }
        if seed & 32 != 0 {
            plan.nodes[0].arm = Some(Id((seed >> 15) % 3));
        }
        if seed & 64 != 0 {
            plan.fields[0].name = ["stack", "tabs", "x", ""][(seed >> 23) as usize % 4];
        }
    }
    let none = |id: Option<Id>| id.map_or(u32::MAX, |v| v.0);
    let nodes = plan
        .nodes
        .iter()
        .flat_map(|n| {
            [
                n.node_type as u32,
                none(n.parent),
                none(n.arm),
                0,
                0,
                0,
                0,
                0,
            ]
        })
        .collect::<Vec<_>>();
    let regions = plan
        .regions
        .iter()
        .flat_map(|r| {
            [
                r.kind as u32,
                none(r.parent),
                none(r.arm),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ]
        })
        .collect::<Vec<_>>();
    let arms = plan.arms.iter().map(|a| a.region.0).collect::<Vec<_>>();
    let (mut a, keys) = list_facts(&plan, &nodes, &regions, &arms);
    a[0] = none(parent);
    a[1] = none(arm);
    let expected = if in_list(&plan, parent, arm) {
        "1"
    } else {
        "0"
    };
    if record {
        let raw = keys.concat();
        let mut n = 0;
        let ends = keys
            .iter()
            .map(|k| {
                n += k.len();
                n.to_string()
            })
            .collect::<Vec<_>>()
            .join(",");
        let hex = |s: &str| s.bytes().map(|v| format!("{v:02x}")).collect::<String>();
        println!(
            "74\t{}\t0,{ends}\t{}\t{}",
            a.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
            hex(&raw),
            hex(expected)
        );
    } else {
        assert_eq!(bridge::emit(74, &a, &keys), expected, "ancestry case {i}");
    }
}

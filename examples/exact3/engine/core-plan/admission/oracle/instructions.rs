// Capture the original send decision with provider facts under independent control.
include!("abi/admission.rs");
use exact_core_plan::SCHEDULED;
#[derive(Clone, Copy, PartialEq)]
struct StrId(u32);
struct Signature {
    name: StrId,
    params: Params,
    ty: u32,
}
struct Params {
    len: u32,
}
struct Plan {
    sources: Vec<Signature>,
    mutations: Mutations,
}
struct Links {
    data: Option<Data>,
}
#[derive(Clone, Copy)]
struct Data {
    sends: bool,
    calls: bool,
    schedule: bool,
}
struct Instruction {
    string: Option<StrId>,
    operand: u64,
    third: u64,
}
struct Mutation {
    then: Option<u32>,
    mode: exact_plan::MutationMode,
    ty: u32,
}
struct Mutations(Option<Mutation>);
impl Mutations {
    fn get(&self, _: usize) -> Option<&Mutation> {
        self.0.as_ref()
    }
}

#[allow(non_snake_case)]
fn send(kind: &str, bits: u32) -> u8 {
    let flag = |i: u32| bits & (1 << i) != 0;
    let SELECT = if flag(0) { 2 } else { 0 };
    let name = StrId(16777215 + u32::from(flag(1)));
    let i = Instruction {
        string: Some(name),
        operand: 16777215 + u64::from(flag(2)),
        third: if flag(3) { 1 << 32 } else { 0 },
    };
    let links = Links {
        data: Some(Data {
            sends: flag(4),
            calls: flag(5),
            schedule: flag(6),
        }),
    };

    let queued = flag(8);
    let then_present = flag(9);
    let mode = if queued {
        exact_plan::MutationMode::Queue
    } else {
        exact_plan::MutationMode::Newest
    };
    let m = Mutations(flag(10).then_some(Mutation {
        ty: u32::from(flag(11)),
        then: then_present.then_some(1),
        mode,
    }));
    let p = Plan {
        sources: if flag(7) {
            vec![Signature {
                name,
                params: Params { len: 0 },
                ty: 1,
            }]
        } else {
            vec![]
        },
        mutations: m,
    };
    let mut result = 0u8;
    let mut mapped = |key: String, n: usize| {
        assert_eq!(n, 1);
        let bit = [
            "send.operand-range",
            "send.signature",
            "send.scheduled",
            "send.unlinked",
            "send.call-unlinked",
            "send.schedule-unlinked",
        ]
        .iter()
        .position(|&k| k == key)
        .unwrap();
        result |= 1 << bit;
    };
    include!("send.rs");
    let actual = ffi::cp_admission_send(
        kind.as_bytes(),
        i.operand,
        i.third,
        name.0,
        SELECT,
        0,
        flag(7),
        flag(10) && flag(11),
        flag(10) && then_present,
        flag(10) && queued,
        flag(4),
        flag(5),
        flag(6),
    )
    .unwrap();
    assert_eq!(actual, result as u32, "{kind} {bits}");
    result
}
fn main() {
    for kind in [
        "sources",
        "fetches",
        "modules",
        "modules.live",
        "unknown",
        "modules.live.",
    ] {
        let data: Vec<_> = (0..4096).map(|i| send(kind, i)).collect();
        println!(
            "{} {}",
            kind,
            data.iter().map(|x| format!("{x:02x}")).collect::<String>()
        );
    }
}

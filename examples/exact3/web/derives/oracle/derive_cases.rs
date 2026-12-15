pub fn cases() {
    for development in [false, true] {
        let plan = Fixture {
            facts: Settings { development },
        };
        for kinds in [
            [0, 0, 0, 0],
            [1, 1, 0, 1],
            [0, 3, 0, 1],
            [1, 2, 0, 1],
            [2, 3, 1, 2],
            [3, 3, 3, 3],
        ] {
            let ids = [22, 3, 17, 1];
            let mut rows = vec![];
            let mut ranges = BTreeMap::<usize, Vec<usize>>::new();
            let mut eager = vec![];
            let mut edges = vec![];
            let mut text = String::new();
            let mut boot = String::new();
            for (rank, &kind) in kinds.iter().enumerate() {
                let start = text.len();
                let id = ids[rank];
                let invoke = format!("d{id}('')");
                if kind != 0 {
                    text += &invoke;
                }
                if kind == 1 {
                    eager.push(rank);
                }
                if kind == 1 || kind == 3 {
                    boot += &format!("{invoke};");
                }
                if kind == 2 || kind == 3 && rank != 1 {
                    for slot in [13 - rank, 1] {
                        ranges.entry(slot).or_default().push(rank);
                        edges.extend([slot as u32, rank as u32]);
                    }
                }
                rows.extend([id as u32, kind, start as u32, (text.len() - start) as u32]);
            }
            let (a, b, c) =
                validators(&plan, &ids, eager, ranges, boot, kinds.contains(&3)).unwrap();
            let csv = |x: &[u32]| x.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
            for (mode, result) in [a, b, c].iter().enumerate() {
                println!(
                    "validation\t{mode}\t{development}\t{}\t{}\t{}\t{}",
                    csv(&rows),
                    csv(&edges),
                    super::hex(&text),
                    if result.is_empty() {
                        "-".into()
                    } else {
                        super::hex(result)
                    }
                );
            }
        }
    }
    for value in ["nav", "s0", "$p[3]", "d17('')"] {
        for ids in [
            vec![],
            vec![(33, 16)],
            vec![(12, 0), (12, 123)],
            vec![(33, 16), (12, 5), (6, 1), (12, 12)],
        ] {
            let ops = ids
                .iter()
                .map(|&(op, n)| Instruction {
                    op: if op == 33 {
                        Opcode::Call
                    } else if op == 12 {
                        Opcode::Field
                    } else {
                        Opcode::LoadSlot
                    },
                    args: [n, 0, 0],
                })
                .collect::<Vec<_>>();
            let result = projected(&ops, value.into());
            let words = ids
                .iter()
                .map(|(op, n)| format!("{op},{n}"))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "project\t{}\t{words}\t{}",
                super::hex(value),
                super::hex(&result)
            );
        }
    }
}
#[derive(PartialEq)]
enum Opcode {
    Call,
    Field,
    LoadSlot,
}
pub(crate) struct Instruction {
    op: Opcode,
    args: [u64; 3],
}
mod exact_plan {
    pub mod bytecode {
        pub(crate) use super::super::Instruction;
    }
    #[derive(PartialEq)]
    pub enum Stdlib {
        Top,
    }
    impl Stdlib {
        pub fn from_wire(id: u8) -> Option<Self> {
            (id == 16).then_some(Self::Top)
        }
    }
}

pub fn projection(value: &str, ops: &[u32]) -> String {
    let decoded = ops
        .chunks_exact(2)
        .map(|p| Instruction {
            op: match p[0] {
                12 => Opcode::Field,
                33 => Opcode::Call,
                _ => Opcode::LoadSlot,
            },
            args: [p[1] as u64, 0, 0],
        })
        .collect::<Vec<_>>();
    projected(&decoded, value.to_owned())
}

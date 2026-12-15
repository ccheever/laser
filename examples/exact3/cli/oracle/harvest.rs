use exact_cli::spec::{ArgKind, Cancellation, Progress, SideEffect};

fn main() {
    harvest_rows();
    // table.rs traverses OPERATIONS for every verb. Exercise the enum
    // domains in full, including cases absent from the pinned table.
    let mut words = String::new();
    for arg in [ArgKind::String, ArgKind::Path, ArgKind::Integer] {
        words.push_str(&format!("0\t{}\t{}\n", arg as u32, arg.word()));
    }
    for effect in [
        SideEffect::WritesFiles,
        SideEffect::Network,
        SideEffect::Spawns,
        SideEffect::Device,
    ] {
        words.push_str(&format!("1\t{}\t{}\n", effect as u32, effect.word()));
    }
    for progress in [Progress::None, Progress::Events] {
        words.push_str(&format!("2\t{}\t{}\n", progress as u32, progress.word()));
    }
    for cancel in [Cancellation::Instant, Cancellation::PerFile] {
        words.push_str(&format!("3\t{}\t{}\n", cancel as u32, cancel.word()));
    }
    std::fs::write("words.tsv", words).unwrap();
}

use exact_cli::{help, reference, spec, table};
use spec::{ArgSpec, FlagSpec, OpSpec, TargetSpec};
use table::OPERATIONS;
#[path = "adapter/pack.rs"]
mod pack;
use pack::Loan;

fn harvest_rows() {
    use serde_json::json;
    use std::fs::write;
    let (mut data, rows) = Loan::table(OPERATIONS);
    let mut cases = String::new();
    let mut add = |op: &OpSpec, offset| {
        let result = json!([offset, op.writes(), op.usage(), help::verb(op)]);
        cases.push_str(&format!("{result}\n"));
    };
    for (op, &offset) in OPERATIONS.iter().zip(&rows) {
        add(op, offset);
    }
    write("grammar.bin", &data.0).unwrap();
    write("top.txt", help::top()).unwrap();
    write("page.md", reference::page()).unwrap();
    write(
        "summary.json",
        json!([help::total_bytes(), help::parser_refusals()]).to_string(),
    )
    .unwrap();

    // Exercise shapes beyond the table, including non-ASCII display widths,
    // a named path, adjacent optional and required positionals and empty text.
    static FLAGS: [FlagSpec; 2] = [
        FlagSpec {
            name: "λ",
            help: "",
        },
        FlagSpec {
            name: "💡",
            help: "x",
        },
    ];
    static ARGS: [ArgSpec; 4] = [
        ArgSpec {
            name: "x",
            kind: ArgKind::String,
            positional: true,
            required: false,
            help: "",
            range: None,
        },
        ArgSpec {
            name: "y",
            kind: ArgKind::Path,
            positional: true,
            required: true,
            help: "y",
            range: None,
        },
        ArgSpec {
            name: "z",
            kind: ArgKind::Path,
            positional: false,
            required: false,
            help: "z",
            range: None,
        },
        ArgSpec {
            name: "n",
            kind: ArgKind::Integer,
            positional: false,
            required: true,
            help: "n",
            range: Some((i64::MIN, i64::MAX)),
        },
    ];
    let mut seed: u32 = 0x6cab0318;
    // An empty-only column distinguishes zero width from one. A 128-byte
    // help field starts with 0x80 in the packed loan, a useful boundary
    // immediately after the last UTF-8 code unit of the flag name.
    const LONG: &str = concat!(
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    );
    for i in 0..34 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = OpSpec {
            verb: "δ help",
            summary: "summary",
            description: "\0\n💡",
            handler: OPERATIONS[0].handler,
            hosts: if i & 1 != 0 { &["web", "ios"] } else { &[] },
            engine: i & 2 != 0,
            host_optional: i & 4 != 0,
            target: if i & 8 != 0 {
                Some(TargetSpec {
                    name: "file",
                    required: i & 16 != 0,
                    help: "path",
                })
            } else {
                None
            },
            flags: match i {
                32 => &[FlagSpec { name: "", help: "" }],
                33 => &[FlagSpec {
                    name: "λ",
                    help: LONG,
                }],
                _ => &FLAGS[..(seed % 3) as usize],
            },
            args: &ARGS[..((seed >> 4) % 5) as usize],
            side_effects: if seed & 64 != 0 {
                &[SideEffect::Network, SideEffect::Device]
            } else {
                &[]
            },
            progress: Progress::Events,
            cancellation: Cancellation::PerFile,
            refusals: table::GLOBAL_REFUSALS,
            output: "{}",
            refused: None,
        };
        add(&op, data.row(&op, i));
    }
    write("cases.jsonl", cases).unwrap();
    write(
        "extra.bin",
        &data.0[std::fs::metadata("grammar.bin").unwrap().len() as usize..],
    )
    .unwrap();
}

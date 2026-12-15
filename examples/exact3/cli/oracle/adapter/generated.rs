// Extra native cross-product of typed rows. The full table stays in the
// three-build replay, including the unsigned capacity boundaries.
use crate::{bridge, help, spec, table};
use spec::{FlagSpec, OpSpec, TargetSpec};

static FLAGS: [FlagSpec; 3] = [
    FlagSpec {
        name: "",
        help: "blank",
    },
    FlagSpec {
        name: "e\u{301}",
        help: "x\0y",
    },
    FlagSpec {
        name: "🪐",
        help: "\n",
    },
];

pub fn exercise() {
    let seed = 0x4487_50ac_97ab_0139_u64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        &table::OPERATIONS[(state % table::OPERATIONS.len() as u64) as usize]
    };
    let mut bytes: u64 = 0;
    let mut checked: u64 = 0;
    for i in 0..1_000_000 {
        let source = next();
        let target = next().target.as_ref().map(|t| TargetSpec {
            name: t.name,
            required: i & 1 != 0,
            help: t.help,
        });
        let op = OpSpec {
            verb: source.verb,
            summary: next().summary,
            description: if i % 13 == 0 {
                "\0\r\n💡"
            } else {
                next().description
            },
            handler: source.handler,
            hosts: next().hosts,
            engine: i & 2 != 0,
            host_optional: i & 4 != 0,
            target,
            flags: if i % 11 == 0 { &FLAGS } else { next().flags },
            args: next().args,
            side_effects: next().side_effects,
            progress: next().progress,
            cancellation: next().cancellation,
            refusals: next().refusals,
            output: source.output,
            refused: source.refused,
        };
        let usage = op.usage();
        let verb = help::verb(&op);
        assert_eq!(bridge::writes(&op), op.writes(), "case {i} {op:?}");
        assert_eq!(bridge::usage(&op), usage, "case {i} {op:?}");
        assert_eq!(bridge::verb(&op), verb, "case {i} {op:?}");
        bytes += (usage.len() + verb.len()) as u64;
        checked += 1;
    }
    std::fs::write(
        "generated.json",
        serde_json::json!({
            "seed": seed.to_string(), "rows": checked, "bytes": bytes,
            "entries": ["writes", "usage", "verb"]
        })
        .to_string(),
    )
    .unwrap();
}

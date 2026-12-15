#[allow(dead_code)]
#[path = "adapter/pack.rs"]
mod pack;
use exact_explore_engine::HostPolicy;

fn literal(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|c| format!("\\x{c:02x}")).collect::<String>()
    )
}

fn policies() {
    let mut inputs: Vec<String> = [HostPolicy::Discard, HostPolicy::Keep]
        .map(|p| p.as_str().into())
        .into();
    inputs.extend(["", "Keep", "discard ", "keep\0", "🧭", "discArd", "kept"].map(String::from));
    let mut seed = 0x43eeu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut v = inputs[(seed >> 24) as usize % 2].clone().into_bytes();
        let i = seed as usize % v.len();
        v[i] ^= 1 << (seed >> 16) % 7;
        inputs.push(String::from_utf8(v).unwrap());
    }
    for (i, s) in inputs.iter().enumerate() {
        let (tag, result) = match HostPolicy::parse(s) {
            Ok(p) => (p as u32, p.as_str().to_owned()),
            Err(e) => (2, e),
        };
        println!(
            "pub fn test_ee_policy_{i}() -> bool:\n\tvar dst: FixedArray[u8, 32]=fixed_new()\n\tlet tag=ee_policy({})\n\tlet n=ee_policy_text(tag:, edit dst: dst.as_mut_slice())\n\treturn tag=={tag} and base_compare(a: dst.as_slice().take(n), b: {})==0",
            literal(s),
            literal(&result)
        );
    }
}

fn main() {
    policies();
    fixtures();
    model_sessions();
}
fn text_vector(name: &str, expr: &str, bytes: &str) {
    println!(
        "pub fn test_ee_{name}() -> bool:\n\tvar dst: FixedArray[u8, 2304]=fixed_new()\n\tlet n={expr}\n\treturn n=={} and base_compare(a: dst.as_slice().take(n), b: {})==0",
        bytes.len(),
        literal(bytes)
    );
}

fn fixtures() {
    use exact_explore_engine::{Prepared, catalogue_replays, schedules};
    use exact_model::fixtures::Fixture;
    for (i, (name, policy, case, control)) in catalogue_replays().unwrap().into_iter().enumerate() {
        for (j, s) in [&case, &control].into_iter().enumerate() {
            let words: Vec<_> = [s.scenario as u64, s.seed]
                .into_iter()
                .chain(s.commands.iter().flat_map(pack::pack))
                .collect();
            println!(
                "pub fn test_ee_decode_catalogue_{i}_{j}() -> bool:\n\tvar m: FixedArray[u64, 1024]=fixed_new()\n\tvar d: FixedArray[u64, 128]=fixed_new()\n\tif ee_decode_schedule(s: {}, edit scratch: m.as_mut_slice(), edit dst: d.as_mut_slice())!={}: return false",
                literal(&s.to_text()),
                words.len()
            );
            for (k, w) in words.iter().enumerate() {
                println!("\tif d[{k}]!={w}: return false");
            }
            println!("\treturn true");
        }
        for (j, s) in [
            name,
            policy.as_str().into(),
            case.to_text(),
            control.to_text(),
        ]
        .iter()
        .enumerate()
        {
            text_vector(
                &format!("catalogue_{i}_{j}"),
                &format!("ee_catalogue(row: {i}, field: {j}, edit dst: dst.as_mut_slice())"),
                s,
            );
        }
    }
    for app in Fixture::ALL {
        let i = app as u32;
        text_vector(
            &format!("source_{i}"),
            &format!("ee_source(app: {i}, edit dst: dst.as_mut_slice())"),
            Prepared::source(app),
        );
        let p = Prepared::compile(app).unwrap();
        for bound in 0..=2 {
            let cases = schedules(&p, bound);
            let mut words = Vec::new();
            for s in &cases {
                assert_eq!(s.seed, 0);
                assert_eq!(s.scenario, i as u16);
                words.push(s.commands.len() as u64);
                for c in &s.commands {
                    words.extend(pack::pack(c));
                }
            }
            let hash = words
                .iter()
                .fold(0u64, |h, v| h.wrapping_mul(1000003).wrapping_add(*v));
            println!(
                "pub fn test_ee_bfs_{i}_{bound}() -> bool:\n\treturn ee_history_digest(app: {i}, depth: {bound}, count: {}, size: {}, expected: {hash})",
                cases.len(),
                words.len()
            );
        }
    }
}

fn model_sessions() {
    use exact_model::{
        Call, Command, DoorSubject, Model, PressMode, SyncCall, fixtures::Fixture, trace_text,
    };
    for app in Fixture::ALL {
        for mode in [PressMode::Posted, PressMode::Synchronous] {
            let mut model = Model::new(app, 100, mode);
            let mut commands = app.setup();
            commands.extend([
                Command::Call {
                    owner: 3,
                    call: Call::Posted,
                    action: 0,
                },
                Command::Call {
                    owner: 3,
                    call: Call::Sync(SyncCall::Press),
                    action: 0,
                },
                Command::Drain,
                Command::End,
                Command::Restore,
            ]);
            let mut text = String::new();
            for c in commands {
                text.push_str(&c.to_text());
                text.push('\n');
                model.step(c);
            }
            let trace = trace_text(&model.records());
            println!(
                "pub fn test_ee_session_{}_{}() -> bool:\n\treturn ee_session_case(app: {}, press: {}, commands: {}, expected: {})",
                app as u32,
                mode as u32,
                app as u32,
                mode as u32,
                literal(&text),
                literal(&trace)
            );
        }
    }
}

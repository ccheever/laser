//! Export checked stages and exact bindings for the offline timing harness.
use laser_tile::*;
#[path = "../src/attention_fixture.rs"]
mod attention_fixture;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("usage: attention_export DIRECTORY SPLITS THREADS".into());
    }
    let dir = std::path::Path::new(&args[0]);
    let splits = args[1].parse::<i64>()?;
    let threads = args[2].parse::<usize>()?;
    let instance = instantiate(
        &parse(include_str!("attend_decode.tile"))?,
        &Parameters::from([
            ("L".into(), 1024),
            ("SPLITS".into(), splits),
            ("D".into(), 64),
        ]),
    )?;
    let options = LoweringOptions {
        threads_per_threadgroup: threads,
        matmul: laser_tile::lowered::MatmulLowering::Scalar,
    };
    let plan = attention::lower(&instance, options)?;
    let reports = attention::check_plan(&plan)?;
    let sources = attention::emit_plan(&plan)?;
    std::fs::create_dir_all(dir)?;
    for (name, source) in ["split", "combine"].into_iter().zip(sources) {
        std::fs::write(dir.join(format!("{name}.metal")), source)?;
    }
    std::fs::write(
        dir.join("schedule.txt"),
        format!("1024 {splits} {threads} {}\n", plan.record_bytes),
    )?;
    for kind in ["uniform", "peaked", "signed"] {
        let inputs = attention_fixture::corpus(1024, kind);
        let envelope = attention::envelope(&instance, options, &inputs)?;
        for (name, buffer) in &inputs {
            std::fs::write(dir.join(format!("{kind}-{name}.bin")), buffer_bytes(buffer))?;
        }
        let mut reference = inputs;
        interpret(&instance, &mut reference)?;
        std::fs::write(
            dir.join(format!("{kind}-gold.bin")),
            buffer_bytes(&reference["out"]),
        )?;
        std::fs::write(
            dir.join(format!("{kind}-envelope.txt")),
            envelope
                .absolute
                .iter()
                .map(|v| format!("{v:.17e}\n"))
                .collect::<String>(),
        )?;
    }
    println!(
        "checked split work={} regions={}; combine work={} regions={}; records={} bytes",
        reports[0].work, reports[0].regions, reports[1].work, reports[1].regions, plan.record_bytes
    );
    Ok(())
}

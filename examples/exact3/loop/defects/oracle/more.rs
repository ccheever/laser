use exact_loop::defects::{run, Record};
use serde_json::json;

fn main() {
    for fields in [
        vec!["--id"],
        vec!["--platform", "other"],
        vec!["--what", "x"],
        vec!["--id", "x", "--id", "y"],
        vec!["--record", "--id"],
        vec!["--platform", "--"],
        vec!["--id", "a", "--platform", "android", "z"],
    ] {
        let args: Vec<_> = fields.iter().map(|s| s.to_string()).collect();
        let err = run(std::path::Path::new("."), &args).unwrap_err();
        println!("{}", json!(["error", fields, err]));
    }
    for (i, exit) in [None, Some(0), Some(-1), Some(i32::MIN), Some(i32::MAX)]
        .into_iter()
        .enumerate()
    {
        let rec = Record {
            id: "x".into(),
            unit: "u".into(),
            seed: "雪".into(),
            platform: "android".into(),
            status: "refused".into(),
            witness: (i != 0).then(|| (0u8..=127).map(char::from).collect()),
            exit,
            revision: "r".into(),
            tree: "t".into(),
            output_sha256: (i != 0).then(|| "a".repeat(64)),
        };
        println!(
            "{}",
            json!([
                "record",
                [
                    rec.id,
                    rec.unit,
                    rec.seed,
                    rec.platform,
                    rec.status,
                    rec.witness,
                    rec.exit,
                    rec.revision,
                    rec.tree,
                    rec.output_sha256
                ],
                serde_json::to_string(&rec).unwrap() + "\n"
            ])
        );
    }
}

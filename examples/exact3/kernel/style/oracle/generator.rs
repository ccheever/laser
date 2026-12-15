// Use the same generator modules as build.rs to record held-out row combinations.
#![allow(dead_code)]
use serde::Deserialize;
use std::fmt::Write as _;

include!("../../schema/build/schema_types.rs");
include!("../build/codec.rs");
include!("../build/rare.rs");
include!("../build/validate.rs");
include!("schema_input.inc");

fn emit(schema: &Schema) {
    let mut out = String::new();
    write_validate_domain(&mut out, schema);
    record(schema, &out, false);
}

fn record(schema: &Schema, out: &str, refused: bool) {
    let input = ks_schema_rows(schema);
    let mut bytes = Vec::new();
    bytes.extend((input.len() as u32).to_le_bytes());
    bytes.extend((out.len() as u32).to_le_bytes());
    bytes.push(u8::from(refused));
    bytes.extend(input);
    bytes.extend(out.as_bytes());
    print!("validate ");
    for byte in bytes {
        print!("{byte:02x}");
    }
    println!();
}

fn main() {
    let mut data: Schema = serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    if let Some(codec) = std::env::args().nth(1) {
        data.styles.truncate(3);
        data.styles[2].codec = codec;
        std::panic::set_hook(Box::new(|info| {
            if let Some(message) = info.payload().downcast_ref::<String>() {
                eprint!("{message}");
                std::process::exit(86);
            }
        }));
        emit(&data);
        return;
    }
    let mut rows = std::mem::take(&mut data.styles);
    emit(&data);
    while !rows.is_empty() {
        data.styles = rows.drain(..rows.len().min(8)).collect();
        emit(&data);
    }
    for flag in 0u8..16 {
        for (row, kind) in data.styles.iter_mut().zip([
            "line-height",
            "dimension",
            "tracks",
            "placement",
            "transitions",
            "animations",
            "f32",
            "enum:Display",
        ]) {
            row.codec = kind.into();
            row.field = "custom-xy_demo 2_test".into();
            row.rare = flag & 1 != 0;
            row.admits_auto = flag & 2 != 0;
            row.refuses_percent = flag & 4 != 0;
            row.ends = flag & 8 != 0;
        }
        emit(&data);
    }
    let mut invalid: Schema =
        serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    invalid.styles.truncate(3);
    for codec in ["garbage".to_string(), "☃".repeat(200)] {
        let failure = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(&codec)
            .output()
            .unwrap();
        assert_eq!(failure.status.code(), Some(86));
        invalid.styles[2].codec = codec;
        record(
            &invalid,
            std::str::from_utf8(&failure.stderr).unwrap(),
            true,
        );
    }
}

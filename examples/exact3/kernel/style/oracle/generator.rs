// Use the same generator modules as build.rs to record held-out row combinations.
#![allow(dead_code)]
use serde::Deserialize;
use std::fmt::Write as _;

include!("../../schema/build/schema_types.rs");
include!("../build/codec.rs");
include!("../build/rare.rs");
include!("../build/validate.rs");
include!("schema_input.inc");
include!("codec_tag.inc");
include!("../build/cold.rs");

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
    vector("validate", &bytes);
}

fn vector(group: &str, bytes: &[u8]) {
    print!("{group} ");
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
    codec_cases(&data);
    let mut rows = std::mem::take(&mut data.styles);
    emit(&data);
    row_cases(&data);
    while !rows.is_empty() {
        data.styles = rows.drain(..rows.len().min(8)).collect();
        emit(&data);
        row_cases(&data);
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
        row_cases(&data);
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
fn codec_record(op: u8, kind: u32, detail: &str, arg: &str, result: Option<&str>) {
    let mut bytes = vec![op, kind as u8];
    bytes.extend((detail.len() as u32).to_le_bytes());
    bytes.extend((arg.len() as u32).to_le_bytes());
    bytes.extend(result.map_or(u32::MAX, |s| s.len() as u32).to_le_bytes());
    bytes.extend(detail.as_bytes());
    bytes.extend(arg.as_bytes());
    bytes.extend(result.unwrap_or_default().as_bytes());
    vector("codec", &bytes);
}

fn codec_cases(schema: &Schema) {
    let mut seen = std::collections::BTreeSet::new();
    for row in &schema.styles {
        let codec = parse_codec(&row.codec);
        let (kind, detail) = codec.ks_kind();
        let id = pascal(&row.field);
        if seen.insert(row.codec.as_str()) {
            codec_record(0, kind, detail, "", Some(&codec.rust_type()));
            codec_record(
                1,
                kind,
                detail,
                &id,
                Some(&codec.decode_expr(&id, row.admits_auto)),
            );
            codec_record(2, kind, detail, "src.v", Some(&codec.encode_stmt("src.v")));
            codec_record(
                3,
                kind,
                detail,
                "",
                Some(if codec.is_copy() { "1" } else { "0" }),
            );
        }
        codec_record(6, u32::from(row.rare), "", &row.field, Some(&at(row)));
    }
    for id in [
        "GridAutoFlow",
        "GridTemplateColumns",
        "GridTemplateRows",
        "GridColumn",
        "GridRow",
        "JustifyItems",
        "Height",
        "GridAuto",
        "",
    ] {
        for (op, seam) in [(4, GridSeam::Decode), (5, GridSeam::Dynamic)] {
            let mut text = String::new();
            let ok = emit_grid_seam(&mut text, id, seam);
            codec_record(op, 0, "", id, ok.then_some(text.as_str()));
        }
    }
}

fn row_cases(schema: &Schema) {
    let rows = ks_schema_rows(schema);
    for mode in 0u8..4 {
        let mut text = String::new();
        match mode {
            0 => emit_style_encoding(&mut text, schema),
            1 => emit_rare_copy(&mut text, schema),
            2 => emit_cold_copy(&mut text, schema),
            _ => emit_inherited_colors(&mut text, schema),
        }
        let mut bytes = vec![mode];
        bytes.extend((rows.len() as u32).to_le_bytes());
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(&rows);
        bytes.extend(text.as_bytes());
        vector("rowcode", &bytes);
    }
}

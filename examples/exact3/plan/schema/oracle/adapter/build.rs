// Declarations only from the pin for the other groups' Rust generators.
include!("shape.rs");
use schema_rows::schema as k;

fn pascal(name: &str) -> String {
    let mut buf = vec![0; 3 * name.len()];
    let n = k::plan_schema_pascal(name.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
fn icon_path(table: &str, field: &str) -> bool {
    k::plan_schema_icon_path(table.as_bytes(), field.as_bytes()).unwrap()
}
fn parse_codec(s: &str) -> Codec {
    let name = || s.split_once(':').unwrap().1.to_owned();
    match k::plan_schema_codec(s.as_bytes()).unwrap() {
        1 => Codec::U8,
        2 => Codec::U16,
        3 => Codec::U32,
        4 => Codec::F64,
        5 => Codec::Str,
        6 => Codec::Enum(name()),
        7 => Codec::Idx(name()),
        8 => Codec::Opt(name()),
        9 => Codec::Range(name()),
        10 => Codec::Code,
        11 => Codec::Bytes,
        12 => Codec::Bool,
        13 => Codec::I32,
        _ => panic!("bad codec {s}"),
    }
}
fn codec_width(codec: &Codec) -> usize {
    use Codec::*;
    let tag = match codec {
        U8 => 1,
        U16 => 2,
        U32 => 3,
        F64 => 4,
        Str => 5,
        Enum(_) => 6,
        Idx(_) => 7,
        Opt(_) => 8,
        Range(_) => 9,
        Code => 10,
        Bytes => 11,
        Bool => 12,
        I32 => 13,
    };
    k::plan_schema_width(tag).unwrap() as usize
}
fn row_width(t: &Table) -> usize {
    let tags: Vec<_> = t
        .fields
        .iter()
        .map(|f| u8::try_from(k::plan_schema_codec(f.codec.as_bytes()).unwrap()).unwrap())
        .collect();
    usize::try_from(k::plan_schema_row_width(&tags).unwrap()).expect("row width exceeds usize")
}

fn generate_source(input: &[u8]) -> Vec<u8> {
    let mut n = input.len() + 64;
    loop {
        let mut source = vec![0; n];
        let size = k::plan_schema_generate(
            input,
            1,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut source,
        )
        .unwrap();
        if size == -1 {
            n = n.checked_mul(2).expect("schema output size overflow");
            continue;
        }
        assert!(size > 0, "schema refusal {size}");
        source.truncate(size as usize);
        return source;
    }
}

fn main() {
    println!("cargo:rerun-if-changed={SCHEMA_PATH}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/codec.rs");
    println!("cargo:rerun-if-changed=build/digest.rs");
    println!("cargo:rerun-if-changed=build/rows.rs");
    let input = std::fs::read(SCHEMA_PATH).unwrap();
    let source = generate_source(&input);
    // Bridge K's validated declarations to the untouched groups.
    let value: serde_json::Value = serde_json::from_slice(&input).unwrap();
    let schema: Schema = serde_json::from_value(value.clone()).unwrap();
    collection::generate(&schema);
    let table_digests: Vec<_> = value["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| format_digest::table_digest(t, &value["opcodes"]))
        .collect();
    let mut w = String::new();
    codec::write_table_ids(&mut w, &schema, &table_digests);
    w.push_str(std::str::from_utf8(&source).unwrap());
    codec::write_encode_and_structure(&mut w, &schema);
    codec::write_decode_and_validate(&mut w, &schema);
    let mut names: Vec<_> = schema.enums.into_iter().collect();
    names.push((
        "Stdlib".into(),
        schema.stdlib.into_iter().map(|f| f.name).collect(),
    ));
    let tables: Vec<_> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    check_code::write_check_code(&mut w, &names, &tables);
    w.push_str("}\n");
    std::fs::write(
        Path::new(&std::env::var("OUT_DIR").unwrap()).join("format.rs"),
        w,
    )
    .unwrap();
}

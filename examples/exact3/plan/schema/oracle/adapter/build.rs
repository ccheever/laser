// Declarations only from the pin for the other groups' Rust generators.
include!("shape.rs");
use schema_rows::schema as k;

fn pascal(name: &str) -> String {
    let mut buf = vec![0; name.len().saturating_mul(3).min(u32::MAX as usize)];
    let n = k::plan_schema_pascal(name.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
fn icon_path(table: &str, field: &str) -> bool {
    k::plan_schema_icon_path(table.as_bytes(), field.as_bytes()).unwrap()
}
fn parse_codec(s: &str) -> Codec {
    let arg = k::plan_schema_codec_arg(s.as_bytes()).unwrap();
    let name = || s[(arg >> 32) as usize..].to_owned();
    match arg as u32 {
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

include!("projection.rs");

fn request(after: u32) -> (u32, String) {
    let mut text = [0; 64];
    let next = k::plan_schema_effect(after, true, &mut text).unwrap();
    assert_ne!(next, 0);
    (
        next as u32,
        std::str::from_utf8(&text[..(next >> 32) as usize])
            .unwrap()
            .to_owned(),
    )
}

fn assemble(ids: &str, source: &[u8], methods: &str) -> Vec<u8> {
    let mut bytes = vec![0; (ids.len() + source.len() + methods.len() + 64).min(u32::MAX as usize)];
    let n =
        k::plan_schema_assemble(ids.as_bytes(), source, methods.as_bytes(), &mut bytes).unwrap();
    assert!(n > 0);
    bytes.truncate(n as usize);
    bytes
}

fn write_output(path: &str, bytes: &[u8]) {
    let dir = std::env::var_os("OUT_DIR").unwrap();
    std::fs::write(std::path::Path::new(&dir).join(path), bytes).unwrap();
}

fn main() {
    let mut after = 0;
    let mut input = Vec::new();
    let mut collection = Vec::new();
    let mut kernel = Vec::new();
    let mut envelope = Vec::new();
    let mut ends = [0; 3];
    let mut output = None;
    let mut refusal: Option<(u32, String)> = None;
    let mut ids = String::new();
    let mut methods = String::new();
    loop {
        let (op, path) = request(after);
        if op == 22 {
            break;
        }
        let completion = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if let Some((stop, reason)) = &refusal {
                if op == *stop {
                    panic!("{reason}");
                }
            }
            match op {
                1..=5 | 8..=10 => println!("{path}"),
                6 => input = std::fs::read(path).expect("read tables/format.json"),
                7 => {
                    let (source, a) = match generate_source(&input) {
                        Ok(data) => data,
                        Err((stop, reason)) => {
                            if stop == op {
                                panic!("{reason}");
                            }
                            refusal = Some((stop, reason));
                            return;
                        }
                    };
                    let schema = Schema {
                        header: a.header,
                        tables: a.tables,
                    };
                    output = Some((schema, source, a.digests, a.enums, a.table_names));
                }
                11 => collection = std::fs::read(path).unwrap(),
                12 => kernel = std::fs::read(path).unwrap(),
                13 => loop {
                    let size =
                        k::plan_env_build(&collection, &input, &kernel, &mut envelope, &mut ends)
                            .unwrap() as usize;
                    assert_ne!(size, 0);
                    if size == envelope.len() {
                        break;
                    }
                    envelope.resize(size, 0);
                },
                14..=16 => {
                    let span = k::plan_schema_section(op, &ends).unwrap();
                    assert_ne!(span, 0);
                    write_output(
                        &path,
                        &envelope[span as u32 as usize..(span >> 32) as usize],
                    )
                }
                _ => {
                    let (schema, source, digests, enums, tables) = output.as_ref().unwrap();
                    match op {
                        17 => codec::write_table_ids(&mut ids, schema, digests),
                        18 => codec::write_encode_and_structure(&mut methods, schema),
                        19 => codec::write_decode_and_validate(&mut methods, schema),
                        20 => {
                            let names: Vec<_> = tables.iter().map(String::as_str).collect();
                            check_code::write_check_code(&mut methods, enums, &names)
                        }
                        21 => write_output(&path, &assemble(&ids, source, &methods)),
                        _ => unreachable!(),
                    }
                }
            }
        }));
        if let Err(error) = completion {
            assert_eq!(k::plan_schema_effect(op, false, &mut []).unwrap(), 0);
            std::panic::resume_unwind(error);
        }
        after = op;
    }
}

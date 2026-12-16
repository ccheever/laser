// Alternate data::decode entry for the two upstream test binaries. K owns
// structural acceptance, exact consumption and canonical bytes. The Rust
// type still supplies shape and constructs its value from accepted bytes.
pub use original_core::*;

#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}

pub mod data {
    pub use original_core::data::*;
    include!("shapes.rs");

    include!("scalar.rs");

    fn discard(op: &str) -> bool {
        if std::env::var("SCHEMA_DISCARD_ENTRY").as_deref() != Ok(op) {
            return false;
        }
        eprintln!("discarded {op}");
        true
    }

    pub fn encode<T: Data + 'static>(value: &T) -> Vec<u8> {
        if std::env::var_os("SCHEMA_TEST_SKIP_DATA").is_none() {
            if let Some(tag) = schema_tag::<T>() {
                let mut out = Writer::new();
                schema_encode_scalar(tag, value, &mut out);
                eprintln!("schema scalar write {tag}");
                if discard("encode") {
                    return original_core::data::encode(value);
                }
                return out.into_bytes();
            }
        }
        original_core::data::encode(value)
    }

    pub fn decode<T: Data + 'static>(bytes: &[u8]) -> Result<T, DecodeError> {
        if std::env::var_os("SCHEMA_TEST_SKIP_DATA").is_some() {
            return original_core::data::decode(bytes);
        }
        if let Some(tag) =
            schema_tag::<T>().filter(|_| std::env::var_os("SCHEMA_STRUCTURAL").is_none())
        {
            let result = schema_decode_scalar(tag, bytes);
            eprintln!("schema scalar read {tag} {}", result.is_ok());
            if discard("decode") {
                return original_core::data::decode(bytes);
            }
            let bits = result?;
            return Ok(*schema_value!(Box, tag, bits).downcast::<T>().unwrap());
        }
        // The invalid growing type has a decoder but its declaration
        // asserts before publishing a shape. Supply its structural tag.
        let shape = if std::any::type_name::<T>() == std::any::type_name::<Vec<()>>() {
            Shape::Seq(Box::new(<()>::shape()), Cap::NONE)
        } else {
            T::shape()
        };
        let mut header = Writer::new();
        shape.encode(&mut header);
        let mut caps = Vec::new();
        capacities(&shape, &mut caps);
        let mut scratch = vec![0; bytes.len()];
        let wire = header.as_bytes();
        let id = match &shape {
            Shape::Record(r) => r.id,
            Shape::Enum(e) => e.id,
            _ => 0,
        };
        // One private column of canonical spans (two u32s per row).
        // The compatibility run also exercises the former K reader.
        let mut graph = None;
        if std::env::var_os("SCHEMA_STRUCTURAL").is_none() {
            let got = crate::gc::gc_schema_declared(
                wire,
                &caps,
                bytes,
                id,
                8,
                &[8, 64, 576],
                1,
                &mut vec![0; 12 + 8 * wire.len()],
                &mut vec![0; bytes.len()],
                &mut scratch,
            )
            .unwrap();
            eprintln!("schema graph code {}", got.code);
            if discard("declared") {
                return original_core::data::decode(bytes);
            }
            if got.code != 10 {
                graph = Some(got);
            }
        }
        let r = match graph {
            Some(got) => got,
            None => {
                // Rust's type declaration may exceed the wire depth.
                // Only declaration refusal selects this reader.
                let old = crate::gc::gc_registration_read_rows(
                    wire,
                    &caps,
                    1,
                    bytes,
                    false,
                    0,
                    0,
                    &mut vec![0; 8 * caps.len()],
                    &mut scratch,
                )
                .unwrap();
                crate::gc::GcSchemaDecoded {
                    code: old.code,
                    at: old.at,
                    why: old.why,
                    tag: old.tag,
                    ty: old.ty,
                    written: old.written,
                }
            }
        };
        eprintln!("schema row code {}", r.code);
        if discard("rows") {
            return original_core::data::decode(bytes);
        }
        let at = r.at as usize;
        match r.code {
            0 => T::decode(&mut Reader::new(&scratch[..r.written as usize])),
            1 => Err(DecodeError::End { at }),
            2 => Err(DecodeError::Invalid {
                at,
                what: match r.why {
                    1 => "a bool",
                    2 => "a length within the bytes",
                    3 => "a count within the bytes",
                    4 => "UTF-8",
                    5 => "the end of the value",
                    6 => "a growing list whose items encode to at least one byte",
                    _ => panic!("bad static shape"),
                },
            }),
            5 => Err(DecodeError::UnknownVariant {
                ty: r.ty,
                tag: r.tag,
            }),
            6 => Err(DecodeError::TooLong {
                capacity: r.ty as usize,
                len: r.tag as usize,
            }),
            _ => panic!("row transport rejected {}", r.code),
        }
    }
}

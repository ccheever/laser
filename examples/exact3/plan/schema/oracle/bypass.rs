// Link only this probe to the instrumented copy of the generated bindings.
// No changes to the adapter functions or to the Cargo test binaries.
#[cfg(not(stock))]
#[path = "adapter/digest.rs"]
mod bridge;
mod digest;
#[cfg(stock)]
use digest as bridge;
use schema_rows::{self as host, schema as api};
use serde_json::json;
use std::panic::{catch_unwind, AssertUnwindSafe};
include!("build_helpers.rs");

#[derive(Clone, Copy, PartialEq, Debug)]
struct Byte(u8);
impl host::Row for Byte {
    const LAYOUT: &'static [u8] = b"1";
    fn project(c: &[u64]) -> Self {
        Byte(c[0] as u8)
    }
}
fn main() {
    let mut checked = Vec::new();
    macro_rules! check {
        ($target:literal, $actual:expr, $expected:expr) => {{
            let expected = $expected;
            let mut compare = || {
                api::take_calls();
                let value = $actual;
                assert_eq!(value, expected, "{}", stringify!($actual));
                assert!(
                    api::take_calls().contains(&$target),
                    "missing K call {} in {}",
                    $target,
                    stringify!($actual)
                );
            };
            compare();
            // Return a default directly from this binding, skipping its
            // K call. Unrelated calls still execute.
            let hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            api::omit($target);
            let rejected = catch_unwind(AssertUnwindSafe(&mut compare)).is_err();
            api::omit("");
            api::alter($target);
            let changed = catch_unwind(AssertUnwindSafe(&mut compare)).is_err();
            api::alter("");
            std::panic::set_hook(hook);
            assert!(
                changed,
                "discarded K answer {} in {}",
                $target,
                stringify!($actual)
            );
            assert!(rejected, "skipped {}", $target);
            checked.push(stringify!($actual));
        }};
    }
    let v = json!({"opcodes":[{}],"tables":[{"A":1,"_p":2}]});
    check!(
        "cells_digest",
        bridge::digest(v.clone()),
        digest::digest(v.clone())
    );
    check!(
        "cells_digest",
        bridge::core_abi_digest(v.clone()),
        digest::core_abi_digest(v.clone())
    );
    check!(
        "cells_digest",
        bridge::table_digest(&v["tables"][0], &v["opcodes"]),
        digest::table_digest(&v["tables"][0], &v["opcodes"])
    );
    check!(
        "build",
        generate_source(include_bytes!("format.json")).unwrap().0,
        include_bytes!("compat.rs").to_vec()
    );
    let input = include_bytes!("format.json");
    let original: serde_json::Value = serde_json::from_slice(input).unwrap();
    check!(
        "build",
        generate_source(input).unwrap().1.digests[0],
        digest::table_digest(&original["tables"][0], &original["opcodes"])
    );
    check!(
        "build",
        generate_source(input).unwrap().1.tables[0].name.clone(),
        original["tables"][0]["name"].as_str().unwrap()
    );
    check!("effect", request(5), (6, "tables/format.json".to_string()));
    check!(
        "section",
        k::plan_schema_section(14, &[1, 3, 9]).unwrap(),
        0x900000003
    );
    check!("assemble", assemble("a", b"b", "c"), b"abc}\n".to_vec());
    check!("pascal", pascal("ɷ_x"), "꟝X");
    check!("icon_path", icon_path("icons", "path"), true);
    check!(
        "codec_arg",
        matches!(parse_codec("idx:nodes"),Codec::Idx(n) if n=="nodes"),
        true
    );
    check!("width", codec_width(&Codec::U16), 2);
    let table = generate_source(input).unwrap().1.tables.remove(0);
    let first_width = table
        .fields
        .iter()
        .map(|f| codec_width(&parse_codec(&f.codec)))
        .sum::<usize>();
    check!("row_width", row_width(&table), first_width);
    check!("wire", host::wire(2, 3), Some(2));
    check!("span", host::span(1, 2, 3), 1..3);
    check!("span", host::indices(1, 2, 3), 1..3);
    check!("vocabulary", host::ordinal("aa\0bb\0", "bb"), Some(1));
    check!("vocabulary", host::name("aa\0bb\0", 1), "bb");
    check!("call", host::call(3, 1, 2, false, 0), 3);
    check!("bit", host::bit(b"01", 1), true);
    check!("remaining", host::empty(2), false);
    check!(
        "rows_step",
        host::positions(3).take(4).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    let rows = host::Rows::<Byte>::lent(b"ab");
    check!("rows_length", rows.len(), 2);
    check!("wire_row", rows.get(1), Some(Byte(b'b')));
    check!("rows_step", rows.iter().next_back(), Some(Byte(b'b')));
    check!("rows_step", rows.iter().next(), Some(Byte(b'a')));
    check!("remaining", rows.iter().size_hint(), (2, Some(2)));
    check!(
        "rows_unpack",
        rows.clone().to_mut().clone(),
        vec![Byte(b'a'), Byte(b'b')]
    );
    let mut owned = rows.clone();
    owned.to_mut();
    check!("wire", owned.get(1), Some(Byte(b'b')));
    println!("{}", serde_json::to_string(&checked).unwrap());
}

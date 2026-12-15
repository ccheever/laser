#![allow(unexpected_cfgs, dead_code, unused_imports)]
include!(env!("SW_PRIVATE"));
use format::write_span;
mod codecs;
mod cut;
mod group;
mod journal;
mod memtable;
mod plan;
mod records;
mod replay;
mod slot;
mod table;
mod work;
use exact_store_web::native as web;
use std::fmt::Write;

include!(env!("SW_INPUT"));

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn crc() {
    // src/native/crc_tests.rs and tests/checks/run.rs
    let bytes = random(1000);
    for (i, (data, split)) in (0..=9)
        .map(|s| (&b"123456789"[..], s))
        .chain([(bytes.as_slice(), 13), (bytes.as_slice(), 512)])
        .chain((0..8).flat_map(|at| {
            let b = &bytes;
            [0, 1, 7, 8, 15, 16, 31, 128, 300].map(move |n| (&b[at..at + n], n / 2))
        }))
        .enumerate()
    {
        let (a, b) = data.split_at(split);
        let want = web::crc32(&[a, b]);
        println!("@export_abi\npub fn test_sw_crc_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!("\tlet first=sw_crc32(prior: 0, bytes: {})", literal(a));
        println!(
            "\tif sw_crc32(prior: first, bytes: {})!={want}: return false",
            literal(b)
        );
        if i < 10 {
            println!("\tlet c=sw_checksum(prior: 0, bytes: {})", literal(a));
            println!(
                "\treturn sw_checksum(prior: c, bytes: {})==3808858755",
                literal(b)
            );
        } else {
            println!("\treturn true");
        }
    }
}

fn main() {
    println!("{}", include_str!("row_tests.lsrk"));
    println!("{}", include_str!("plan_tests.lsrk"));
    println!("{}", include_str!("cut_tests.lsrk"));

    println!("{}", include_str!("table_tests.lsrk"));
    println!("{}", include_str!("group_tests.lsrk"));
    println!("{}", include_str!("chain_tests.lsrk"));
    println!("{}", include_str!("tree_tests.lsrk"));
    println!("{}", include_str!("frame_tests.lsrk"));
    println!("{}", include_str!("index_tests.lsrk"));
    println!("{}", include_str!("cursor_tests.lsrk"));
    println!("{}", include_str!("reader_tests.lsrk"));
    println!("{}", include_str!("answer_tests.lsrk"));
    println!("{}", include_str!("run_block_tests.lsrk"));
    run::vectors();
    table::traversal();
    table::estimates();
    plan::stored();
    cut::queued();
    group::walk();
    group::tests();
    table::tests();
    cut::tests();
    plan::tests();
    memtable::tests();
    crc();
    matrix();
    codecs::tests();
    codecs::words();
    slot::tests();
    slot::meters();
    journal::tests();
    journal::private_state();
    records::tests();
    replay::tests();
    log::windows();
}

fn matrix() {
    // All lengths and offsets from native/crc_tests.rs. The two large
    // cases are streamed to stay below the test runner's stack limit.
    let bytes = random((1 << 20) + 8);
    for a in 0..8 {
        let answers: Vec<_> = (0..=300)
            .flat_map(|len| web::crc32(&[&bytes[a..a + len]]).to_le_bytes())
            .collect();
        codecs::case("matrix", a);
        println!(
            "\tlet data={}\n\tlet answers={}",
            literal(&bytes[..308]),
            literal(&answers)
        );
        println!("\tlet b=data.tail({a})\n\tfor n in 0..<301:\n\t\tlet want=answers.read_u32_le(n*4)\n\t\tif sw_crc32(prior: 0, bytes: b.take(n))!=want: return false\n\t\tif sw_crc_eight(prior: 0, bytes: b.take(n))!=want: return false\n\treturn true");
    }
    for a in [0, 3] {
        let want = web::crc32(&[&bytes[a..a + (1 << 20)]]);
        codecs::case("large", a);
        let seed = 0x5eed_u64.wrapping_add((a as u64).wrapping_mul(0x9E3779B97F4A7C15));
        println!(
            "\tvar x: u64={seed}\n\tvar buf: FixedArray[u8, 1024]=fixed_new()\n\tvar c: u32=0"
        );
        println!("\tfor i in 0..<1024:\n\t\tfor j in 0..<1024:\n\t\t\tx=x+%0x9E3779B97F4A7C15\n\t\t\tlet y=(x^(x>>30))*%0xBF58476D1CE4E5B9\n\t\t\tlet z=(y^(y>>27))*%0x94D049BB133111EB\n\t\t\tbuf[j]=as_u8(z^(z>>31))\n\t\tc=sw_crc_eight(prior: c, bytes: buf.as_slice())\n\treturn c=={want}");
    }
    let b = &bytes[..1000];
    web::take_crc32_bytes();
    let want = web::crc32(&[&b[..13], &b[13..512], &b[512..]]);
    let total = web::take_crc32_bytes();
    codecs::case("meter", 0);
    println!(
        "\tvar m: FixedArray[u64, 1]=fixed_new()\n\tlet b={}",
        literal(b)
    );
    println!("\tlet c=sw_metered(prior: 0, bytes: b.take(13), edit meter: m.as_mut_slice())");
    println!(
        "\tlet d=sw_metered(prior: c, bytes: b.tail(13).take(499), edit meter: m.as_mut_slice())"
    );
    println!("\tlet e=sw_metered(prior: d, bytes: b.tail(512), edit meter: m.as_mut_slice())");
    println!("\tif sw_take_crc32_bytes(edit meter: m.as_mut_slice())!={total}: return false\n\treturn e=={want} and m[0]==0");
}

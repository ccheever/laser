use crate::{drawing_layout::number, hex, module};
use std::fmt::Write;

pub fn build(
    signature: &[u8],
    id: u32,
    pages: u32,
    heap: u32,
    draw: &str,
    sections: &str,
) -> Vec<u8> {
    with_heap(
        signature,
        id,
        pages,
        &format!(r#"(global (export "__heap_base") i32 (i32.const {heap}))"#),
        draw,
        sections,
    )
}

fn with_heap(
    signature: &[u8],
    id: u32,
    pages: u32,
    global: &str,
    draw: &str,
    sections: &str,
) -> Vec<u8> {
    let mut quoted = String::new();
    for b in signature {
        write!(&mut quoted, "\\{b:02x}").unwrap();
    }
    wat::parse_str(format!(
        r#"(module
        (@custom "exact.drawer.layout" "{quoted}")
        (memory (export "memory") {pages} {pages})
        {global}
        (func (export "draw_layout") (result i32) i32.const {id})
        {draw} {sections})"#
    ))
    .unwrap()
}

pub fn vectors() {
    let (layout, sig, id) = number();
    let check = |bytes: &[u8], pages: u32| {
        let (status, pixels, data) = match module::check(bytes, pages.into(), &layout) {
            Ok(m) => (0, u8::from(m.pixels), m.bytes),
            Err(e) => (5, 0, e.into_bytes()),
        };
        println!(
            "module\t{pages}\t{}\t00\t{status}\t{}\t{pixels}",
            hex(bytes),
            hex(&data)
        );
    };
    let run = r#"(func (export "draw_run") (param i32 i32 i32) (result i32) i32.const 0)"#;
    let rgba = r#"(func (export "draw_rgba") (param i32 i32 i32 i32) (result i32) i32.const 0)"#;
    for heap in [8, 16] {
        for offset in [
            "(i32.add (i32.const -1) (i32.const 9))",
            "(i32.sub (i32.const 0) (i32.const -8))",
            "(i32.mul (i32.const -2147483644) (i32.const 2))",
        ] {
            check(
                &build(
                    &sig,
                    id,
                    1,
                    heap,
                    run,
                    &format!(r#"(data {offset} "12345678")"#),
                ),
                1,
            );
        }
        // WAT folds memory zero to the implicit form. Force the flag-2 encoding.
        let mut bytes = build(&sig, id, 1, heap, run, "");
        bytes.extend([11, 15, 1, 2, 0, 0x41, 4, 0x0b, 8]);
        bytes.extend(b"12345678");
        check(&bytes, 1);
    }
    for global in [
        r#"(global (export "__heap_base") i32 (i32.add (i32.const 8) (i32.const 8)))"#,
        r#"(global $a i32 (i32.const 16)) (global (export "__heap_base") i32 (global.get $a))"#,
    ] {
        check(&with_heap(&sig, id, 1, global, run, ""), 1);
    }
    for raw in malformed() {
        check(&build(raw.as_bytes(), id, 1, 256, run, ""), 1);
    }
    for (heap, draw) in [
        (0, run),
        (4, run),
        (12, run),
        (8, run),
        (9, run),
        (256, run),
        (65384, run),
        (65392, run),
        (65536, run),
        (65544, run),
        (65496, rgba),
        (65504, rgba),
        (256, rgba),
        (256, ""),
        (256, crate::PIXELS),
    ] {
        check(&build(&sig, id, 1, heap, draw, ""), 1);
    }
    for draw in [
        r#"(func (export "draw_rgba"))"#,
        r#"(func (export "draw_run") (param i32 i32) (result i32) i32.const 0)"#,
        r#"(func (export "draw_run") (param i32 i32 i32) (result f64) f64.const 0)"#,
    ] {
        check(&build(&sig, id, 1, 256, draw, ""), 1);
    }
    for section in [
        r#"(global i64 (i64.mul (i64.add (i64.const -1) (i64.const 2)) (i64.const 128)))"#,
        r#"(global v128 (v128.const i32x4 0 1 2 3)) (global f64 (f64.const -1.5)) (global f32 (f32.const 0))"#,
        r#"(global funcref (ref.null func)) (global externref (ref.null extern))"#,
        r#"(type $fn (func)) (func (param (ref null $fn)) (result (ref null $fn)) local.get 0)"#,
        r#"(global $g i64 (i64.const -4)) (global i64 (global.get $g))"#,
        r#"(func $f) (global funcref (ref.func $f))"#,
        r#"(data (i32.const 256) "\ff\80\40\ff")"#,
        r#"(global $base i32 (i32.const -1))
        (data (i32.add (i32.mul (i32.sub (global.get $base) (i32.const -129)) (i32.const 2)) (i32.const 0)) "\ff\80\40\ff") (data (i32.const 120) "earlier") (data "passive")"#,
        r#"(data (i32.const -1) "abcd")"#,
        r#"(data (i32.const -64) "abcd")"#,
        r#"(data (i32.const -8192) "abcd")"#,
        r#"(func $initialize) (start $initialize)"#,
        r#"(@custom "x" "private") (@custom "z" "hidden")"#,
        r#"(@custom "exact.drawer.layout" "more")"#,
        rgba,
    ] {
        for heap in [256, 264] {
            check(&build(&sig, id, 1, heap, run, section), 1);
        }
    }
    for text in [
        r#"(module)"#,
        r#"(module (memory 1 1))"#,
        r#"(module (memory 1))"#,
        r#"(module (memory 1 2))"#,
        r#"(module (import "foo" "bar" (func)))"#,
        r#"(module (import "foo" "bar" (memory 1 1)))"#,
    ] {
        check(&wat::parse_str(text).unwrap(), 1);
    }
    // Audit F1 and F2: type forms, GC constants and heap globals that the
    // validator accepts. Each module is otherwise a valid drawer.
    let quoted: String = sig.iter().map(|b| format!("\\{b:02x}")).collect();
    let whole = |pages: u32, body: &str| {
        wat::parse_str(format!(
            r#"(module (@custom "exact.drawer.layout" "{quoted}") (memory (export "memory") {pages} {pages}) {body})"#
        ))
        .unwrap()
    };
    let layout_fn = format!(r#"(func (export "draw_layout") (result i32) i32.const {id})"#);
    let heap = r#"(global (export "__heap_base") i32 (i32.const 1024))"#;
    for types in [
        format!(r#"(rec (type $t (func (result i32)))) (func (export "draw_layout") (type $t) i32.const {id})"#),
        format!(r#"(type $t (sub final (func (result i32)))) (func (export "draw_layout") (type $t) i32.const {id})"#),
        format!(r#"(rec (type $t (sub final (func (result i32))))) (func (export "draw_layout") (type $t) i32.const {id})"#),
        format!(r#"(type (struct)) {layout_fn}"#),
        format!(r#"(type (func)) (type (func (param i64))) (type (array i8)) {layout_fn}"#),
        format!(r#"(rec (type (func)) (type (func))) {layout_fn}"#),
        format!(r#"(rec) {layout_fn}"#),
        format!(r#"(type (sub (func))) {layout_fn}"#),
        format!(r#"(type $a (sub (func))) (type (sub final $a (func))) {layout_fn}"#),
        format!(r#"(rec (type (struct (field i32)))) {layout_fn}"#),
        format!(r#"(type (func (param (ref null 0)))) {layout_fn}"#),
        format!(r#"(type (func (param i31ref anyref eqref) (result (ref null func)))) {layout_fn}"#),
        format!(r#"{layout_fn} (global i31ref (ref.i31 (i32.const 5)))"#),
        format!(r#"{layout_fn} (global (mut i31ref) (ref.i31 (i32.const -2147483648)))"#),
        format!(r#"{layout_fn} (global i31ref (ref.i31 (i32.mul (i32.add (i32.const 1) (i32.const 2)) (i32.sub (i32.const 7) (i32.const 3)))))"#),
        format!(r#"{layout_fn} (global anyref (ref.i31 (i32.const 3))) (global eqref (ref.null eq)) (global externref (ref.null extern))"#),
        format!(r#"{layout_fn} (global (ref null i31) (ref.null i31)) (global i64 (i64.const -9223372036854775808))"#),
        format!(r#"{layout_fn} (global $g i32 (i32.const 9)) (global i31ref (ref.i31 (global.get $g)))"#),
        format!(r#"{layout_fn} (tag $e) (table 1 funcref) (elem (i32.const 0) func $f) (func $f)"#),
    ] {
        check(&whole(1, &format!("{heap} {types} {run}")), 1);
    }
    // WAT writes `sub final` without supertypes as a bare 0x60. Splice the
    // explicit forms into the type section of a plain drawer instead.
    for prefix in [&[0x4fu8, 0x00][..], &[0x4e, 0x01, 0x4f, 0x00], &[0x4e, 0x01, 0x50, 0x00]] {
        let bytes = whole(1, &format!("{heap} {layout_fn} {run}"));
        let (mut at, mut out) = (8, bytes[..8].to_vec());
        while at < bytes.len() {
            let id = bytes[at];
            let (mut len, mut shift, mut p) = (0usize, 0, at + 1);
            loop {
                let b = bytes[p];
                len |= usize::from(b & 127) << shift;
                shift += 7;
                p += 1;
                if b < 128 {
                    break;
                }
            }
            let mut body = bytes[p..p + len].to_vec();
            if id == 1 {
                let first = body.iter().position(|&b| b == 0x60).unwrap();
                body.splice(first..first, prefix.iter().copied());
            }
            out.push(id);
            let mut n = body.len();
            while n >= 128 {
                out.push((n as u8 & 127) | 128);
                n >>= 7;
            }
            out.push(n as u8);
            out.extend(body);
            at = p + len;
        }
        check(&out, 1);
    }
    for (pages, global) in [
        (65536, r#"(global (export "__heap_base") i32 (i32.const -2147483648))"#),
        (65536, r#"(global (export "__heap_base") i32 (i32.const 2147483640))"#),
        (65536, r#"(global (export "__heap_base") i32 (i32.const -8))"#),
        // Sweep survivor wasm.lsrk:37: a last LEB byte of exactly 0x40.
        (65536, r#"(global (export "__heap_base") i32 (i32.const -64))"#),
        (65536, r#"(global (export "__heap_base") i32 (i32.const -8192))"#),
        (1, r#"(global (export "__heap_base") (mut i32) (i32.const 1024))"#),
        (1, r#"(global (export "__heap_base") i32 (i32.const 1024))"#),
        (1, r#"(global (export "__heap_base") i64 (i64.const 1024))"#),
        (1, r#"(global (export "__heap_base") i31ref (ref.i31 (i32.const 1024)))"#),
        (1, r#"(global $a i32 (i32.const 1024)) (global (export "__heap_base") i32 (i32.add (global.get $a) (i32.const 0)))"#),
    ] {
        check(&whole(pages, &format!("{global} {layout_fn} {run}")), pages);
    }
    check(&whole(1, &format!(r#"{heap} (func (export "draw_layout") (result i32) i32.const -64) {run}"#)), 1);
    check(b"broken", 1);
    check(&build(&sig, id ^ 1, 1, 256, run, ""), 1);
    for pages in [1, 17, 18, 65536] {
        check(&build(&sig, id, 18, 256, run, ""), pages);
    }
    for name in ["draw_run", "memory", "__heap_base", "draw_layout"] {
        let mut bytes = build(&sig, id, 1, 256, run, "");
        let p = bytes
            .windows(name.len())
            .position(|s| s == name.as_bytes())
            .unwrap();
        bytes[p] = b'_'.wrapping_add(2);
        check(&bytes, 1);
    }
    let mut seed = 0x94ab13u32;
    for _ in 0..15 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        check(
            &build(
                &sig,
                id,
                1,
                seed & 65528,
                if seed & 1 == 0 { run } else { rgba },
                &format!("(data (i32.const {}) \"blob\")", seed >> 16),
            ),
            1,
        );
    }
}

pub fn malformed() -> &'static [&'static str] {
    &[
        r#"{"version":-1,"args":[{"Scalar":"Number"}]}"#,
        r#"{"version":4294967296,"args":[]}"#,
        r#"{"version":3,"args":[{"Scalar":"Number"0]}"#,
        r#"{"version":3,"args":["args"]}"#,
        r#"{"version":3,"args":[{"args":"Number"}]}"#,
        r#"{"version":3,"args":[{"Scalar":"\ud800"}]}"#,
        r#"{"version":3,"args":[{"Scalar":"\udfff"}]}"#,
        r#"{"version":3,"args":[{"Scalar":{"bad":1}}]}"#,
        r#"{"version":3,"args":[{"List":{"Record":[["x"]]}}]}"#,
    ]
}

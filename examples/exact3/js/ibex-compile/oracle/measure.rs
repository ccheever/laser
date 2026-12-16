use exact_js_api::RuntimeFault;
use exact_js_ibex_compile::{compile_bundle, compile_module, compile_module_graph, BundleInput};
use std::{hint::black_box, time::Instant};

#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("JIC_ABI"));
}

fn bench(laser: bool) {
    let source = "const count = 42; export {count};";
    let start = source.find("export").unwrap();
    let bindings = [(String::from("total"), String::from("count"))];
    let locals = b"\x05\0\0\0count";
    let clock = Instant::now();
    let mut total = 0u32;
    for _ in 0..20000 {
        let s = black_box(source);
        if laser {
            let mut t = [0; 768];
            let mut b = [0; 64];
            let mut r = [0; 256];
            let mut dst = [0; 128];
            let result = k::jic_admit(
                s.as_bytes(),
                start as u64,
                s.len() as u64,
                black_box(locals),
                &mut t,
                &mut b,
                &mut r,
                &mut dst,
            )
            .unwrap();
            assert_eq!(result, 0);
            black_box(dst);
        } else {
            black_box(BundleInput::admit(s, start..s.len(), black_box(&bindings)).unwrap());
        }
        total += 1;
    }
    println!("{} {total}", clock.elapsed().as_nanos());
}

fn compare(got: u64, dst: &[u8], err: Option<RuntimeFault>, s: &str) {
    let (tag, detail) = match err {
        Some(RuntimeFault::ForbiddenGlobal { name }) => (3, name),
        Some(RuntimeFault::InvalidBytecode { detail }) => (7, detail),
        None => {
            assert_eq!(got, 0, "{s:?}");
            return;
        }
        x => panic!("{s:?} {x:?}"),
    };
    assert_eq!(got >> 32, tag, "{s:?}");
    assert_eq!(&dst[..got as u32 as usize], detail.as_bytes(), "{s:?}");
}

fn generated() {
    let mut seed = 0xb3409cd3u32;
    let mut t = [0; 4096];
    let mut b = [0; 256];
    let mut report = [0; 2048];
    let mut dst = [0; 2048];
    let mut tmp = [0; 512];
    let mut err = [0; 512];
    let prefixes = [
        "",
        "π;",
        "//x\n",
        "({a:[1]});",
        "typeof window;",
        "self;",
        "\u{60}${42}\u{60};",
        "/*",
        "1e+",
        "'a\\'b';",
        "navigator;",
        "document;",
        "\\u0077indow;",
        "window;",
        "eval();",
        "/a/;",
    ];
    let locals = [
        "",
        "self",
        "okay",
        "typeof document",
        "Date.now()",
        "'",
        "/* */",
        "navigator",
    ];
    let bundle = BundleInput::admit("export {};", 0..10, &[]).unwrap();
    let mut n = 0;
    let mut emitted = 0;
    let mut admitted = 0;
    let mut opts = [0; 4];
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let prefix = prefixes[(seed >> 28) as usize];
        let local = locals[((seed >> 21) & 7) as usize];
        let s = format!("{prefix}/*{seed}*/export {{}};");
        let a = s.len() - 10 + ((seed >> 23) & 1) as usize;
        let z = s.len() + ((seed >> 24) & 1) as usize;
        let bindings = [("document".to_string(), local.to_string())];
        let mut packed = (local.len() as u32).to_le_bytes().to_vec();
        packed.extend(local.as_bytes());
        let expected = BundleInput::admit(&s, a..z, &bindings).err();
        let r = k::jic_admit(
            s.as_bytes(),
            a as u64,
            z as u64,
            &packed,
            &mut t,
            &mut b,
            &mut report,
            &mut dst,
        )
        .unwrap();
        if expected.is_none() {
            assert_eq!(u32::from_le_bytes(dst[..4].try_into().unwrap()), a as u32);
            assert_eq!(u32::from_le_bytes(dst[4..8].try_into().unwrap()), z as u32);
            admitted += 1;
        }
        compare(r, &dst, expected, &s);
        let end = if seed & 2 == 0 { seed as usize + 11 } else { 9 };
        let range = (seed & 1 == 0).then_some(0..end);
        let r = k::jic_compile_bundle(
            b"q",
            0,
            10,
            range.is_some(),
            0,
            end as u64,
            &mut dst,
            &mut opts,
        )
        .unwrap();
        compare(r, &dst, compile_bundle("q", &bundle, range).err(), &s);

        let name = format!("q{seed}.ts");
        if i % 1000 < 2 {
            let factor = 2 + (seed >> 16) % 8;
            let init = (seed >> 24) % 10;
            let inc = 1 + (seed >> 8) % 9;
            let text = if i % 1000 == 0 {
                format!("export const v{seed} = {};", seed >> 1)
            } else {
                match (seed >> 20) % 4 {
                    0 => format!("export function f{seed}(x) {{ return x.length * {factor}; }}"),
                    1 => format!("export function f{seed}(x: number): {{ tag: string }} {{\n  return {{ tag: `v{seed}=${{x}}` }};\n}}"),
                    2 => format!("let c = {init};\nexport function f{seed}(x: string): number {{\n  c += {inc};\n  return x.length * {factor} + c;\n}}"),
                    _ => format!("let c = {init};\nexport function f{seed}(x: string): string {{\n  c += {inc};\n  return `${{c}}:${{x.toUpperCase()}}`;\n}}"),
                }
            };
            let module = compile_module(&name, &text).unwrap();
            let r = k::jic_compile_module(
                name.as_bytes(),
                text.as_bytes(),
                &mut t,
                &mut b,
                &mut report,
                &mut dst,
                &mut opts,
            )
            .unwrap();
            assert_eq!(r, 6);
            let bytes =
                k::jic_lower(name.as_bytes(), text.as_bytes(), opts[0] != 0, &mut dst).unwrap();
            assert_eq!(bytes >> 32, 2, "{text}");
            assert_eq!(&dst[..bytes as u32 as usize], module.bytes, "{name}: {text}");
            emitted += 1;
        } else {
            let text = format!("{s} window;");
            let r = k::jic_compile_module(
                name.as_bytes(),
                text.as_bytes(),
                &mut t,
                &mut b,
                &mut report,
                &mut dst,
                &mut opts,
            )
            .unwrap();
            compare(r, &dst, compile_module(&name, &text).err(), &text);
        }
        let spec = format!(
            "{name}{}\n\"",
            char::from_u32(seed % 0x110000).unwrap_or('?')
        );
        let r = k::jic_compile_module_graph(spec.as_bytes(), &mut opts).unwrap();
        assert_eq!(r, 6);
        let r = k::jic_resolve(spec.as_bytes(), b"\x01\0\0\0q", &mut err).unwrap();
        assert_eq!(r >> 32, 7);
        let r = k::jic_missing_entry(
            spec.as_bytes(),
            &err[..r as u32 as usize],
            &mut tmp,
            &mut dst,
        )
        .unwrap();
        compare(
            r,
            &dst,
            compile_module_graph(&spec, &[("q", "")]).err(),
            &spec,
        );
        n += 1;
    }
    println!("{n} {admitted} {emitted}");
}

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "rust" => bench(false),
        "k" => bench(true),
        "generated" => generated(),
        _ => unreachable!(),
    }
}

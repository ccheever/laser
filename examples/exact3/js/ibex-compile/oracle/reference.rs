use exact_js_api::{BytecodeFormat, CompiledModule, RuntimeFault};
use exact_js_ibex_compile::{
    compile_bundle, compile_module, compile_module_graph, BundleInput, PACKAGE_MAX_FUNCTIONS,
};

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn result(r: Result<Vec<u8>, RuntimeFault>) -> String {
    let (tag, bytes) = match r {
        Ok(bytes) => (2, bytes),
        Err(RuntimeFault::ForbiddenGlobal { name }) => (3, name.into_bytes()),
        Err(RuntimeFault::InvalidBytecode { detail }) => (7, detail.into_bytes()),
        other => panic!("{other:?}"),
    };
    format!("{tag}\t{}", hex(&bytes))
}
fn module(name: &str, r: Result<CompiledModule, RuntimeFault>) -> String {
    result(r.map(|m| {
        assert_eq!(m.name, name);
        assert_eq!(m.format, BytecodeFormat::Ibex);
        m.bytes
    }))
}
fn pack(words: &[&str]) -> String {
    let mut out = Vec::new();
    for s in words {
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    }
    hex(&out)
}
fn admit(s: &str, a: usize, b: usize, locals: &[&str]) {
    let bindings: Vec<_> = locals
        .iter()
        .map(|x| ("window".to_string(), x.to_string()))
        .collect();
    let r = BundleInput::admit(s, a..b, &bindings).map(|_| {
        [a as u32, b as u32]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect()
    });
    println!(
        "admit\t{}\t{a}\t{b}\t{}\t{}",
        hex(s.as_bytes()),
        pack(locals),
        result(r)
    );
}
fn main() {
    let original = include_str!(env!("JIC_SOURCE"));
    let bypass = original
        .split_once("let src = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for s in [
        bypass,
        "navigator",
        "self",
        "document",
        "'oops",
        "/*",
        "\\u0",
        "1e+",
        "eval(); self; document",
        "12345678901234567890123456789012345678901234567890e+",
        "w\\u0069ndow",
        "typeof window; document",
        "\u{60}x${navigator}\u{60}",
    ] {
        let r = compile_module("bypass.ts", s);
        assert!(matches!(r, Err(RuntimeFault::ForbiddenGlobal { .. })));
        println!("check\t{}\t{}", hex(s.as_bytes()), module("bypass.ts", r));
    }
    println!("limit\t{PACKAGE_MAX_FUNCTIONS}");
    for (s, a, b) in [
        ("", 0, 0),
        ("export {};", 0, 10),
        ("export {};", 0, 9),
        ("export {};", 0, 11),
        ("export {};", 1, 0),
        ("export {};", 0, usize::MAX),
        ("export {};", 1usize << 32, (1usize << 32) + 10),
        ("export {;", 0, 9),
        ("exporT {};", 0, 10),
        ("export {x}", 0, 10),
        ("xexport {};\n", 1, 11),
        ("πexport {};", 2, 12),
        ("πexport {};", 1, 12),
        ("export {};π", 0, 11),
        ("window", 0, 1),
        ("export {a};", 0, 11),
        ("export {???};", 0, 13),
    ] {
        admit(s, a, b, &[]);
    }
    for locals in [
        &["window"][..],
        &["x", "self", "document"],
        &["typeof window", "/*"],
        &["", "ok", "ok"],
        &["'window'", "Date.now()"],
    ] {
        admit("export {};", 0, 10, locals);
        admit("bad", 0, 3, locals);
        admit("navigator", 0, 1, locals);
    }
    let mut seed = 0x49b6_8771u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let prefix = ["π", "let x=1;", "/*x*/", "", "typeof window;", "self;"][(seed % 6) as usize];
        let s = format!("{prefix}export {{}};");
        admit(
            &s,
            prefix.len() + ((seed >> 5) & 1) as usize,
            s.len() + ((seed >> 6) & 1) as usize,
            &[["x", "window", "self", ""][((seed >> 9) & 3) as usize]],
        );
    }
    let s = "export {};";
    let input = BundleInput::admit(s, 0..s.len(), &[]).unwrap();
    for range in [
        None,
        Some(0..9),
        Some(1..10),
        Some(0..usize::MAX),
        Some(0..10),
    ] {
        let (present, start, end) = range.clone().map_or((0, 0, 0), |r| (1, r.start, r.end));
        println!(
            "bundle\t{present}\t{start}\t{end}\t{}",
            module("a.ts", compile_bundle("a.ts", &input, range))
        );
    }
    for (name, s) in [
        ("a.js", ""),
        ("x.ts", "export {};"),
        ("test.mjs", "  //a\n"),
        ("abc.tsx", "export const cost: number = 42;"),
        ("code.mts", "const n: number = 33; export {n};"),
        ("foo.js", "import 'absent';"),
        ("foo.js", "export { nothing };"),
        ("m.js", "export const count = 32767;"),
        ("hello.ts", "export const pi = 32768;"),
        ("ab.js", "export const x = 2147483647;"),
    ] {
        println!(
            "module\t{}\t{}\t{}",
            hex(name.as_bytes()),
            hex(s.as_bytes()),
            module(name, compile_module(name, s))
        );
    }
    for key in [
        "A", "Red", "Zero", "abc", "q", "thing", "value", "zzz", "$d_0", "_av", "x9",
    ] {
        let s = format!("export const {key} = 11;");
        println!(
            "module\t{}\t{}\t{}",
            hex(b"sample.ts"),
            hex(s.as_bytes()),
            module("sample.ts", compile_module("sample.ts", &s))
        );
    }
    for n in [0, 1, 2, 127, 128, 256, 123456] {
        let s = format!("export const x = {n};");
        println!(
            "module\t{}\t{}\t{}",
            hex(b"a.js"),
            hex(s.as_bytes()),
            module("a.js", compile_module("a.js", &s))
        );
    }
    for spec in ["a", "", "a\"\t\\\r\n\0", "Δ\u{301}\u{7f}"] {
        println!(
            "missing\t{}\t{}",
            hex(spec.as_bytes()),
            module(spec, compile_module_graph(spec, &[]))
        );
    }
    for names in [
        &["a.js"][..],
        &["a.jsx", "a.js", "a.js"],
        &["x", "a", "a.js"],
    ] {
        let items: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (*n, ["", "export const x = 1;", "export const x = 2;"][i]))
            .collect();
        println!(
            "graph\t{}\t{}",
            pack(names),
            module("a.js", compile_module_graph("a.js", &items))
        );
    }
    let file = include_str!(env!("APPLE"));
    let source = file
        .split_once("const MODULE: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let android = include_str!(env!("ANDROID")).split_once("const MODULE: &str = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    let note = file.split_once("\"let turns").unwrap().1.split_once("\"",).unwrap().0;
    let note = "let turns".to_owned() + &note.replace("\\n", "\n");
    let count = file.split_once("let ts_src = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
    for s in [
        source,
        &source
            .replace("countChars", "f")
            .replace("text", "x")
            .replace("spin", "stop")
            .replace("* 2", "* 6"),
        "export function size(x) { if (x === \"wait\") { while (true) {} } return x.length * 7; }",
        "export function lengthOf(s) { return s.length * 3; }",
        "export function lengthOf(s) { return s.length; }",
        "export function label(x) { return x.length * 4; }",
        "export function size(x) { if (x === \"stop\") { while (true) {} } return x.length * 3; }",
        count,
        &count.replace("formatCount","make").replace("count","n").replace("label","title").replace("items=","qty "),
        &count.replace("label","z").replace("items=","msg"),
        &note,
        &note.replace("formatNote","next").replace("turns","i").replace("body","s").replace(" += 1"," += 4").replace(" = 0"," = 2").replace("}:", "}!"),
        "export function A(s) { return s.length; }",
        "export function zz(s) { return s.length; }",
        android,
        &android.replace("doubleLen","f").replace("label","q").replace("counter","z").replace("* 2","* 9").replace(" += 1"," += 3").replace(" = 0"," = 5"),
        &android.replace("doubleLen","A").replace("label","q"),
        &android.replace("doubleLen","z"),
        &android.replace(" = 0", " = 9"),
        &note.replace("turns","z").replace("}:", &format!("}}{}", "X".repeat(56))),

    ] {
        println!(
            "module\t{}\t{}\t{}",
            hex(b"app.ts"),
            hex(s.as_bytes()),
            module("app.ts", compile_module("app.ts", s))
        );
    }
}

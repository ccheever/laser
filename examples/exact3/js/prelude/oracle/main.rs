include!(env!("BENCH"));
#[path = "adapter/lib.rs"]
mod k;
use exact_js_api::RuntimeFault;
fn answer(use_k: bool, s: &str) -> Option<String> {
    let result = if use_k {
        k::check_forbidden_globals(s)
    } else {
        exact_js_prelude::check_forbidden_globals(s)
    };
    match result {
        Ok(()) => None,
        Err(RuntimeFault::ForbiddenGlobal { name }) => Some(name),
        r => panic!("{r:?}"),
    }
}
fn main() {
    assert_eq!(exact_js_prelude::FORBIDDEN_GLOBALS, k::FORBIDDEN_GLOBALS);
    for limit in [u32::MAX, u32::MAX-1] {
        for n in [1u32, (1<<31)-1,1<<31,limit-1,limit] {
            assert_eq!(k::next_capacity(n as usize,limit) as u64,(2*u64::from(n)).min(u64::from(limit)));
        }
    }
    let raw = std::fs::read("inputs").unwrap();
    let mut bytes_in = &raw[..];
    let mut src = Vec::new();
    while !bytes_in.is_empty() {
        let n = u32::from_le_bytes(bytes_in[..4].try_into().unwrap()) as usize;
        src.push(std::str::from_utf8(&bytes_in[4..4 + n]).unwrap());
        bytes_in = &bytes_in[4 + n..];
    }
    src.extend([
        "",
        "window;document",
        "eval('');self",
        "typeof self",
        "Date.now();crypto;setTimeout(x);window",
        "'",
        "/*",
        "0x",
        "'\\x'",
        "'\\",
        "new Function()",
        "navigator;window",
        "globalThis",
        "Math.random()",
        "\0",
        "\\uZZZZ",
        "export const t=`a${document}`",
    ]);
    let arg = std::env::args().nth(1);
    if arg.is_none() {
        for (i, s) in src.iter().enumerate() {
            let expected = answer(false, s);
            println!(
                "pub fn test_jp_{i}() -> bool:\n  return jp_case(s:{},fault:{},name:{})",
                bytes(s),
                expected.is_some(),
                bytes(&expected.unwrap_or_default())
            );
        }
    } else if arg.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut count = 0;
        let mut check = |s: &str| {
            let actual = if skip { None } else { answer(true, s) };
            assert_eq!(answer(false, s), r9_answer(actual, || answer(false,s)), "{s:?}");
            count += 1;
        };
        for s in &src {
            check(s)
        }
        for n in [0, 1, 8, 64, 1000, 4096, 8192] {
            check(&("eval(x);".repeat(n) + "document"))
        }
        for i in 0..generated(1000000) {
            let x = i.wrapping_mul(2654435761);
            let s = src[(x >> 12) as usize % src.len()];
            let left = [
                "/*x*/", "typeof ", "//\n", "(`\n${", "let a=", "'\\", "eval(0);", "",
            ][(x & 7) as usize];
            let right = [
                "",
                ";self",
                "}`)",
                "\n//",
                ";window",
                ";navigator",
                "\0",
                ";document",
            ][(x >> 4 & 7) as usize];
            check(&format!("{left}{s}{right}/*{x}*/"));
        }
        println!("matched {count} sources");
    } else {
        bench(10000, |k, i| {
            std::hint::black_box(answer(k, src[i % src.len()]));
        });
    }
}

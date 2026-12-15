use super::*;
use std::io::Write;
fn literal(b: &[u8]) -> String {
    b.iter().map(|x| format!("\\x{x:02x}")).collect()
}
#[test]
fn engine_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_LIB").unwrap()).unwrap();
    writeln!(
        f,
        "@export_abi\npub fn test_ibx_engine() -> bool:\n\tfacets no_gc, fuel"
    )
    .unwrap();
    for n in [0, 1, 2048, 2304, 65536, 1048576, usize::MAX] {
        let cfg = EngineConfig {
            max_stack_bytes: n,
            runaway_timeout_ms: n as u64,
            ..Default::default()
        };
        let e = IbexEngine::new(cfg).unwrap();
        writeln!(
            f,
            "\tif ibx_frames({n})!={} or ibx_turn_fuel({n})!={}: return false",
            e.vm_config().max_frames,
            e.turn_fuel_budget()
        )
        .unwrap();
    }
    for timed in [true, false] {
        for oom in [true, false] {
            let code = match exc_fault(&EngineConfig::default(), String::new(), timed, oom) {
                RuntimeFault::TurnTimeout { .. } => 1,
                RuntimeFault::MemoryLimitExceeded { .. } => 2,
                RuntimeFault::RuntimeError { .. } => 0,
                _ => panic!(),
            };
            writeln!(
                f,
                "\tif ibx_exc(timed: {timed}, oom: {oom})!={code}: return false"
            )
            .unwrap();
        }
    }
    writeln!(f, "\treturn true").unwrap();

    for (i, src) in [
        "export const n=1;",
        "export const n=Date.now();",
        "export const n=Math.random();",
        "throw 1;",
        "Date.now(); throw 1;",
    ]
    .into_iter()
    .enumerate()
    {
        let module = exact_js_ibex_compile::compile_module("probe.js", src).unwrap();
        let mut e = IbexEngine::new(EngineConfig::default()).unwrap();
        let outcome = match e.ensure_module_cache(&module) {
            Err(_) => 3,
            Ok(()) => match e.cached.unwrap().module {
                CachedModule::Template { .. } => 1,
                CachedModule::FreshEval => 2,
            },
        };
        writeln!(f,"@export_abi\npub fn test_ibx_cache_{i}() -> bool:\n\treturn ibx_cache(failed: {},thrown: {},contained: false,micro: false,draws: {},reads: {},calls: 0)=={outcome}",i>=3,i>=3,(i==2) as u8,(i==1||i==4) as u8).unwrap();
    }
    let text = (0..=160).filter_map(char::from_u32).collect::<String>() + "\u{2028}日\u{2029}🦉";
    let RuntimeFault::RuntimeError { detail } = reply_fault(text.clone()) else {
        panic!()
    };
    for (reply, expected) in [(true, detail), (false, one_line(&text))] {
        writeln!(
            f,
            "@export_abi
pub fn test_ibx_message_{reply}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8, {}]=fixed_new()
	let expected=b\"{}\"
	if ibx_message(text: b\"{}\", reply: {reply}, edit dst: buf.as_mut_slice())!={}: return false
	for i in 0..<expected.len:
		if buf[i]!=expected[i]: return false
	return true",
            expected.len(),
            literal(expected.as_bytes()),
            literal(text.as_bytes()),
            expected.len()
        )
        .unwrap();
    }
    for (i, bytes) in [with_capabilities(), with_every_optional_section()]
        .into_iter()
        .enumerate()
    {
        let end = ibc_end(&verify_module_header(&bytes).unwrap()).unwrap();
        writeln!(f,"@export_abi\npub fn test_ibx_end_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_ibc_end(b\"{}\\x5a\")=={end}",literal(&bytes)).unwrap();
    }
}

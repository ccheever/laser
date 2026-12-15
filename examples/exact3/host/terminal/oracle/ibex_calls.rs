// Exercise the public carrier through actual successful calls, exceptions
// and missing exports. The unmodified and adapted outputs must agree.
use exact_plan::Value;
use exact_terminal::ibex::{BytecodeFormat, CompiledModule, IbexModule};

fn main() {
    let bytes = std::fs::read(std::env::var_os("TERM_MODULE").unwrap()).unwrap();
    let mut module = IbexModule::from_bytes("terminal.ts", &bytes).unwrap();
    let mut seed = 0x7245_95a3_u32;
    for i in 0..128 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if i % 31 == 30 {
            module.replace_module(CompiledModule {
                name: "terminal.ts".into(),
                format: BytecodeFormat::Ibex,
                bytes: bytes.clone(),
            });
        }
        let export = ["echo", "missing", "fail", "echo"][(seed >> 30) as usize];
        let arg = format!("terminal-{}-{seed}", ["", "é", "月", "🙂"][i % 4]);
        let before = module.faults();
        let result = module.call(export, &[Value::str(&arg)], None);
        assert_eq!(
            result.is_ok(),
            export == "echo",
            "call {i} {export} {result:?}"
        );
        if let Ok(ref value) = result {
            assert_eq!(*value, Value::str(&arg));
        }
        println!(
            "ibex {export} {before} {} {} {result:?}",
            result.is_ok(),
            module.faults()
        );
    }
}

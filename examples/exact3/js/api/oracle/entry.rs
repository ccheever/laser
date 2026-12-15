use exact_engine_api::Call;
use exact_js_api::*;
include!("stub.inc");

fn main() {
    let cfg = EngineConfig::default();
    println!("{cfg:?}");
    let fault = RuntimeFault::MemoryLimitExceeded { limit_bytes: 1024 };
    println!(
        "{} {:?} {fault} {:?}",
        fault.retires_vm(),
        fault.prefix(),
        fault.to_call_failure("echo")
    );
    let mode = ExecutionMode::StatelessCall;
    let rule = EXECUTION_MODE_GLOBALS[0];
    println!(
        "{:?} {:?}",
        rule.access(mode, false),
        global_access(rule.name, mode, false)
    );
    let args = Value::list(vec![Value::Number(42.0)]).to_bytes();
    println!("{:?}", decode_arg_list(&args));
    let module = CompiledModule {
        name: "app.ts".into(),
        format: BytecodeFormat::QuickJsNg,
        bytes: vec![1, 2],
    };
    let factory = |cfg: &EngineConfig| {
        println!("factory {cfg:?}");
        Ok(StubEngine {
            config: cfg.clone(),
            retired: false,
            fault_once: None,
        })
    };
    let mut dispatcher = match StatelessDispatcher::new(cfg, factory, module, Default::default()) {
        Ok(d) => d,
        Err(err) => {
            println!("{err:?}");
            return;
        }
    };
    let call = Call {
        capability: 7u64,
        target: "items".into(),
        source: "echo".into(),
        args,
    };
    println!("{:?}", dispatcher.answer(&call));
    println!(
        "{:?} {} {}",
        dispatcher.records(),
        dispatcher.replacements(),
        dispatcher.live_vm_count()
    );
}

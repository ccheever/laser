use exact_engine_api::Call;
use exact_js_api::*;
include!("stub.inc");

fn main() {
    let i = std::env::var("ENTRY_CASE")
        .unwrap_or_default()
        .parse::<usize>()
        .unwrap_or(0);
    let sample = i % 3;
    let cfg = EngineConfig::default();
    println!("{cfg:?}");
    let fault = [
        RuntimeFault::MemoryLimitExceeded { limit_bytes: 1024 },
        RuntimeFault::TurnTimeout { timeout_ms: 99 },
        RuntimeFault::EngineRetired {
            prior_fault: "timed out".into(),
        },
    ][sample]
        .clone();
    println!(
        "{} {:?} {fault} {:?}",
        fault.retires_vm(),
        fault.prefix(),
        fault.to_call_failure("echo")
    );
    // Split at and around a four-byte scalar. Include both placeholder bytes
    // inside payloads so substitution cannot reinterpret input as a template.
    let long = format!("{}🦀\\x01\\x02{}", "a".repeat(65535), "あ".repeat(22500));
    let detail = RuntimeFault::UnknownExport { name: long.clone() };
    let msg = detail.to_call_failure(&long).message;
    for text in [msg, detail.to_string()] {
        println!(
            "{} {}",
            text.len(),
            text.bytes()
                .fold(0u64, |h, b| h.wrapping_mul(257).wrapping_add(b.into()))
        );
    }
    let mode = [
        ExecutionMode::StatelessCall,
        ExecutionMode::StatefulActor,
        ExecutionMode::DrivenVerify,
    ][sample];
    let rule = EXECUTION_MODE_GLOBALS[i];
    println!("{}", rule.name);
    println!(
        "{:?} {:?}",
        rule.access(mode, false),
        global_access(rule.name, mode, false)
    );
    let args = Value::list(vec![Value::Number(
        [42.0, -0.5, 2048.0, 1.0, -8.0, 0.125][i],
    )])
    .to_bytes();
    println!("{:?}", decode_arg_list(&args));
    println!("{:?}", decode_arg_list(&[6, 1, 8]));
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

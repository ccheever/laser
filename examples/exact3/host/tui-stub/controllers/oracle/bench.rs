#![allow(dead_code, unused_imports)]
use exact_plan::{TypeKind, Value, builder::PlanBuilder};
use exact_terminal::SurfaceStore;
use ibex_compile::{CompileOptions, compile_source};
use ibex_vm::{Vm, VmConfig};
use std::hint::black_box;
use std::sync::{Arc, Mutex};
use std::time::Instant;

mod tui_abi {
    include!(env!("TUI_ABI"));
}
mod adapted {
    pub mod surface_js {
        include!(env!("TUI_SURFACE"));
    }
    pub mod wire {
        include!(env!("TUI_WIRE"));
    }
}

const N: usize = 20_000;
macro_rules! run {
    ($module:ident,$work:expr) => {{
        use $module::{surface_js, wire};
        let mut vm = Vm::new(VmConfig {
            lockdown: false,
            ..Default::default()
        })
        .unwrap();
        if $work == "wire" {
            let mut b = PlanBuilder::new(0, 0);
            let num = b.primitive(TypeKind::Number);
            let list = b.list(num);
            let plan = b.plan();
            let input = Value::list((0..8).map(|i| Value::Number(i as f64 + 0.125)).collect());
            let expected = input.to_bytes();
            let raw = Value::list(vec![input]).to_bytes();
            let roots = vm.roots.handles.len();
            let mut sum = 0u64;
            let start = Instant::now();
            for _ in 0..N {
                let args =
                    wire::decode_call_args_to_js(&mut vm, plan, &[list], black_box(&raw)).unwrap();
                let bytes =
                    wire::encode_js_result_to_plan_bytes(&mut vm, plan, args[0], list).unwrap();
                assert_eq!(bytes, expected);
                assert_eq!(vm.roots.handles.len(), roots);
                sum += bytes.iter().map(|x| *x as u64).sum::<u64>();
            }
            (start.elapsed(), sum)
        } else {
            let logs = Mutex::new(Vec::new());
            surface_js::install_surface_tui_api(
                &mut vm,
                Arc::new(SurfaceStore::new()),
                Arc::new(|| {}),
            )
            .unwrap();
            let ibc = compile_source(
                "globalThis.total=0; tui.surface('s').onResize(() => {globalThis.total+=1;});",
                &CompileOptions {
                    filename: "measure.ts".into(),
                    return_module_namespace: true,
                    ..Default::default()
                },
            )
            .unwrap();
            vm.run_module(ibc).unwrap();
            let changed = [("s".to_string(), Default::default())];
            let roots = vm.roots.handles.len();
            let start = Instant::now();
            for _ in 0..N {
                surface_js::dispatch_surfaces_changed(&mut vm, black_box(&changed), &logs);
                assert_eq!(vm.roots.handles.len(), roots);
            }
            let elapsed = start.elapsed();
            let sum = vm.get_global("total").as_f64().unwrap() as u64;
            assert_eq!(sum, N as u64);
            assert!(logs.into_inner().unwrap().is_empty());
            surface_js::clear_surface_tui_api();
            (elapsed, sum)
        }
    }};
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let (elapsed, checksum) = match args[2].as_str() {
        "k" => run!(adapted, args[1]),
        "rust" | "control" => run!(exact_tui_stub, args[1]),
        _ => unreachable!(),
    };
    println!("{} {}", elapsed.as_nanos(), checksum);
}

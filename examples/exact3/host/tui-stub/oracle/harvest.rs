use exact_tui_stub::reload::GenerationRing;
use std::sync::Arc;

fn rings() {
    let source = include_str!("../tests/reload_integration.rs");
    let stages: Vec<u64> = source
        .split(".stage_ts_reload(")
        .skip(1)
        .map(|s| s.split(',').next().unwrap().trim().parse().unwrap())
        .collect();
    assert!(!stages.is_empty());
    let mut seed = 0x7d3199a1u32;
    for cap in [0, 1, 2, 3, 8] {
        let mut ring = GenerationRing::new(cap);
        let mut actions = vec![(0, 0), (3, 0), (2, 0), (3, 0)];
        actions.extend(stages.iter().map(|g| (2, *g)));
        actions.extend([(3, 0), (3, 0), (2, u64::MAX)]);
        for _ in 0..28 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            actions.push((if seed >> 30 == 0 { 3 } else { 2 }, seed as u64));
        }
        actions.extend([(3, 0); 9]);
        println!("pub fn test_tui_ring_{cap}() -> bool:");
        println!("\tvar state: FixedArray[u32, 3]=fixed_new()");
        println!("\tvar ids: FixedArray[u64, 8]=fixed_new()");
        for (i, (action, generation)) in actions.into_iter().enumerate() {
            let mut popped = false;
            if action == 2 {
                ring.push(
                    generation,
                    Arc::from(generation.to_le_bytes()),
                    Arc::from([i as u8]),
                );
            } else if action == 3 {
                popped = ring.pop_to_previous().is_some();
            }
            let current = ring.current();
            // The input ordinal identifies the artifact pair even for duplicate generations.
            let token = if action == 2 { i + 1 } else { 0 };
            let top = current.map_or(0, |e| e.ibc_bytes[0] as usize + 1);
            println!(
                "\tif not tui_ring_case(edit state: state.as_mut_slice(), edit ids: ids.as_mut_slice(), action: {action}, capacity: {cap}, generation: {token}, present: {}, top: {top}, rollback: {}, popped: {popped}): return false",
                current.is_some(),
                ring.can_rollback()
            );
        }
        println!("\treturn true");
    }
}
fn main() {
    signatures();
    conversions();
    argument_vectors();
    session_trace();
    surface_keys();
    frames();
    rings();
    text();
    metrics();
    hot();
    real_pipe();
    fields();
    statuses();
    state_bag();
    native_errors();
}
use exact_tui_stub::reload::{OverlayMode, ReloadDiagnostic, ReloadPhase, current_stub_profile};

fn bytes(s: &str) -> String {
    let literal: String = s.as_bytes().iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{literal}\"")
}

fn text() {
    println!("pub fn test_tui_labels() -> bool:");
    let src = include_str!("../tests/reload_integration.rs");
    let modes: Vec<_> = src
        .split("send cmd = setMode(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect();
    assert_eq!(modes.len(), 3);
    let inputs = [
        "",
        "idle",
        "compiling",
        "staged",
        "waiting_for_match",
        "applying",
        "error",
        "auto",
        "errors-only",
        "off",
        " OFF ",
        "error ",
        "errOr",
        "off\n",
        "\t\u{3000}auto\u{a0}",
        "a\0'\t\n\r\"\\🐟\u{1b}",
        "\u{7f}\u{301}",
        "\u{85}",
        "waiting_for_matcH",
        "error0",
    ];
    for s in modes.into_iter().chain(inputs) {
        let phase = ReloadPhase::parse(s);
        let (mode, answer) = match OverlayMode::parse_strict(s) {
            Ok(m) => (m as u32, m.as_str().to_string()),
            Err(e) => (3, e),
        };
        println!(
            "\tif not tui_text_case(raw: {}, phase: {}, label: {}, mode: {mode}, answer: {}): return false",
            bytes(s),
            phase as u32,
            bytes(phase.as_str()),
            bytes(&answer)
        );
    }
    println!(
        "\treturn tui_label_case(tag: 9, expected: {})",
        bytes(current_stub_profile())
    );
    println!("pub fn test_tui_diagnostics() -> bool:");
    for mask in 0..16 {
        let mut d = ReloadDiagnostic::simple("tui", "⛵ fault");
        if mask & 1 != 0 {
            d.file = Some("π.ts".to_string());
        }
        if mask & 2 != 0 {
            d.line = Some(if mask < 8 { 0 } else { u32::MAX });
        }
        if mask & 4 != 0 {
            d.column = Some(7);
        }
        if mask & 8 != 0 {
            d.fix = Some("later".to_string());
        }
        println!(
            "\tif not tui_diag_case(mask: {mask}, file: {}, line: {}, column: {}, id: {}, message: {}, expected: {}): return false",
            bytes(d.file.as_deref().unwrap_or("")),
            d.line.unwrap_or_default(),
            d.column.unwrap_or_default(),
            bytes(&d.id),
            bytes(&d.message),
            bytes(&d.format_one_line())
        );
    }
    println!("\treturn true");
}
use exact_tui_stub::KernelMetricsRegistry;
fn metrics() {
    let registry = KernelMetricsRegistry::default();
    let kernel = include_str!("../tests/kernel_override_integration.rs");
    let name = kernel
        .split(".entry(\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let entry = registry.entry(name);
    let transitions = [
        (0, 0),
        (1, 1),
        (2, 999),
        (2, 1001),
        (3, 1),
        (1, 2),
        (3, 2),
        (4, 0),
        (2, u64::MAX),
        (1, u64::MAX),
        (2, 0),
        (1, 0),
    ];
    println!("pub fn test_tui_metrics() -> bool:");
    println!("\tvar state: FixedArray[u64, 4]=fixed_new()");
    for (op, value) in transitions {
        match op {
            0 => (),
            1 => entry.set_vm_active(value),
            2 => entry.record_call_us(value),
            3 => entry.set_fault(value.to_string()),
            4 => entry.set_aot_active(),
            _ => unreachable!(),
        }
        let row = registry.snapshot().pop().unwrap();
        assert_eq!(row.name, name);
        assert_eq!(row.last_error, entry.last_error());
        let fault = row
            .last_error
            .as_deref()
            .map_or(0, |e| e.parse::<u64>().unwrap());
        println!(
            "\tif not tui_metric_case(edit state: state.as_mut_slice(), op: {op}, value: {value}, active: {}, generation: {}, ms: {}, fault: {fault}): return false",
            u32::from(row.is_vm),
            row.generation,
            row.last_ms.to_bits()
        );
    }
    println!("\treturn true");
    let mut keys = vec![name];
    println!("pub fn test_tui_metric_index() -> bool:");
    for key in ["", name, "z", "zx", "rastera", "a", "🎨", "λ", "A", "a"] {
        let table = keys.join("");
        println!("\tif true:");
        println!("\t\tvar ends: FixedArray[u32, {}]=fixed_new()", keys.len());
        let mut end = 0;
        for (i, s) in keys.iter().enumerate() {
            end += s.len();
            println!("\t\tends[{i}]={end}");
        }
        let n = keys.len();
        let _ = registry.entry(key);
        let snap = registry.snapshot();
        let index = snap.iter().position(|v| v.name == key).unwrap();
        println!(
            "\t\tif not tui_index_case(names: {}, ends: ends.as_slice(), key: {}, index: {index}, exists: {}): return false",
            bytes(&table),
            bytes(key),
            n == snap.len()
        );
        if n != snap.len() {
            keys.insert(index, key);
        }
    }
    println!("\treturn true");
}
use exact_tui_stub::reload::{self, WorkerReloadEvent};
use ibex_compile::{CompileOptions, compile_source};
use ibex_vm::{Vm, VmConfig};
use std::sync::{Mutex, mpsc};

fn script(vm: &mut Vm, body: &str) {
    let source = format!("const hot = globalThis.tui.hot; {body}");
    let ibc = compile_source(
        &source,
        &CompileOptions {
            filename: "trace.ts".into(),
            return_module_namespace: true,
            ..CompileOptions::default()
        },
    )
    .unwrap();
    if let Err(e) = vm.run_module(ibc) {
        panic!(
            "{body}: {e:?} {}",
            vm.inspect_pending_exception().format_with_stack()
        );
    }
}

fn hot() {
    for enabled in [false, true] {
        let mut vm = Vm::new(VmConfig {
            lockdown: false,
            ..VmConfig::default()
        })
        .unwrap();
        let (tx, rx) = mpsc::channel();
        let logs = Mutex::new(Vec::new());
        reload::install_hot_reload_api(&mut vm, enabled, tx, Arc::new(|| {}), Arc::default())
            .unwrap();
        script(
            &mut vm,
            "globalThis.seen=0; globalThis.setTimeout=()=>5; globalThis.setInterval=()=>6;
              globalThis.clearTimeout=(n)=>{globalThis.seen=globalThis.seen*10+(n===5 ? 5 : 0)};
              globalThis.clearInterval=(n)=>{globalThis.seen=globalThis.seen*10+(n===6 ? 6 : 0)};",
        );
        reload::install_staging_timer_guard(&mut vm);
        println!("pub fn test_tui_hot_{enabled}() -> bool:");
        println!("\tvar session: FixedArray[u64, 5]=fixed_new()");
        println!("\tvar items: FixedArray[u64, 48]=fixed_new()");
        println!("\tvar n: u32=0");
        println!("\tvar seen: u64=0");
        // Install, stage, commit, visible-only update, register, drain, cancel.
        let steps = [
            (0, u64::from(enabled)),
            (5, 1),
            (6, 2),
            (1, 1),
            (5, 3),
            (5, 4),
            (6, 5),
            (6, 6),
            (7, 0),
            (8, 0),
            (9, 0),
            (10, 0),
            (2, 1),
            (11, 1),
            (11, 1),
            (12, 0),
            (3, 7),
            (1, 9),
            (5, 7),
            (6, 8),
            (13, 5),
            (13, 6),
            (14, 0),
            (12, 9),
            (11, 9),
            (2, 1),
            (12, 1),
            (12, 1),
            (1, 10),
            (13, 5),
            (15, 0),
            (2, 10),
            (7, 0),
            (4, 42),
            (16, 0),
        ];
        for (stage, (op, x)) in steps.into_iter().enumerate() {
            match op {
                0 => (),
                1 | 2 => reload::set_hot_reload_staging(&mut vm, x, op == 1),
                3 => reload::set_hot_reload_visible_generation(&mut vm, x),
                4 => reload::dispatch_reload_status(
                    &mut vm,
                    reload::ReloadStatus {
                        enabled,
                        generation: x,
                        ..Default::default()
                    },
                    &logs,
                ),
                5 | 6 => {
                    let method = if op == 5 { "onCommit" } else { "dispose" };
                    script(
                        &mut vm,
                        &format!("hot.{method}(()=>{{globalThis.seen=globalThis.seen*10+{x};}});"),
                    );
                }
                7 => script(&mut vm, "hot.apply();"),
                8 => script(&mut vm, "hot.rollback();"),
                9 => script(&mut vm, "hot.resetKernel('raster');"),
                10 => script(&mut vm, "hot.setAutoReload(false);"),
                11 => reload::run_on_commit_for_gen(&mut vm, x, &logs),
                12 => reload::dispose_hot_gen(&mut vm, x, &logs),
                13 => script(
                    &mut vm,
                    if x == 5 {
                        "setTimeout(()=>{},1);"
                    } else {
                        "setInterval(()=>{},1);"
                    },
                ),
                14 => reload::cancel_staging_timers(&mut vm),
                15 => reload::commit_staging_timers(&mut vm),
                16 => script(&mut vm, "hot.setOverlay('off');"),
                _ => unreachable!(),
            }
            script(
                &mut vm,
                "globalThis.visible=hot.generation;globalThis.reported=hot.status().generation;",
            );
            let number = |vm: &mut Vm, k: &str| vm.get_global(k).as_f64().unwrap() as u64;
            let visible = number(&mut vm, "visible");
            assert_eq!(visible, number(&mut vm, "reported"));
            let observed = number(&mut vm, "seen");
            let (kind, id) = match rx.try_recv().ok() {
                None => (0, 0),
                Some(WorkerReloadEvent::RequestReload { req_id }) => (2, req_id),
                Some(WorkerReloadEvent::RequestRollback { req_id }) => (3, req_id),
                Some(WorkerReloadEvent::ResetKernel { req_id, name }) if name == "raster" => {
                    (6, req_id)
                }
                Some(WorkerReloadEvent::SetAutoReload { enabled: false }) => (4, 0),
                Some(WorkerReloadEvent::SetOverlay {
                    mode: OverlayMode::Off,
                }) => (5, 0),
                v => panic!("event {v:?} at {stage}"),
            };
            assert!(rx.try_recv().is_err());
            println!(
                "\tif not tui_hot_case(edit session: session.as_mut_slice(), edit items: items.as_mut_slice(), edit n:, edit seen:, op: {op}, x: {x}, visible: {visible}, observed: {observed}, kind: {kind}, req_id: {id}): return false"
            );
        }
        assert!(logs.into_inner().unwrap().is_empty());
        reload::clear_hot_reload_api();
        println!("\treturn true");
    }
}
#[path = "../src/wake.rs"]
mod wake;

fn real_pipe() {
    use rustix::fs::{OFlags, fcntl_getfl};
    use rustix::io::{Errno, read};
    use std::os::fd::BorrowedFd;
    let pipe = wake::WakePipe::new().unwrap();
    // The wake owner outlives this borrowed descriptor.
    let fd = unsafe { BorrowedFd::borrow_raw(pipe.read_raw_fd()) };
    assert!(fcntl_getfl(fd).unwrap().contains(OFlags::NONBLOCK));
    let mut b = [0u8; 2];
    assert_eq!(read(fd, &mut b[..]), Err(Errno::AGAIN));
    pipe.signal();
    assert_eq!(read(fd, &mut b[..]).unwrap(), 1);
    assert_eq!(b[0], 1);
    for _ in 0..513 {
        pipe.signal();
    }
    pipe.drain();
    assert_eq!(read(fd, &mut b[..]), Err(Errno::AGAIN));
    pipe.signal();
    pipe.drain();
    assert_eq!(read(fd, &mut b[..]), Err(Errno::AGAIN));
}
fn fields() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let (tx, rx) = mpsc::channel();
    let logs = Mutex::new(Vec::new());
    let registry = Arc::new(KernelMetricsRegistry::default());
    registry.entry("raster").set_vm_active(21);
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), registry).unwrap();
    let record = |vm: &mut Vm, kind: u32, mask: u32, expr: &str| {
        script(
            vm,
            &format!("globalThis.keys=Object.keys({expr}).join(',');"),
        );
        let v = vm.get_global("keys");
        let s = ibex_vm::coerce::to_string_val(vm, v).unwrap();
        println!(
            "\tif not tui_shape_case(kind: {kind},mask: {mask},names: {}): return false",
            bytes(&s)
        );
    };
    println!("pub fn test_tui_shapes() -> bool:");
    record(&mut vm, 0, 0, "hot");
    record(&mut vm, 1, 0, "hot.status()");
    record(&mut vm, 4, 0, "hot.kernels()[0]");
    for mask in 0..16 {
        let diagnostic = ReloadDiagnostic {
            file: (mask & 1 != 0).then(|| "file.ts".into()),
            line: (mask & 2 != 0).then_some(0),
            column: (mask & 4 != 0).then_some(4),
            fix: (mask & 8 != 0).then(|| "retry".into()),
            ..ReloadDiagnostic::simple("example", "fault")
        };
        reload::dispatch_reload_status(
            &mut vm,
            reload::ReloadStatus {
                enabled: true,
                last_error: Some(vec![diagnostic]),
                ..Default::default()
            },
            &logs,
        );
        record(&mut vm, 2, mask, "hot.status().lastError[0]");
    }
    script(&mut vm, "hot.apply().then((r)=>{globalThis.result=r});");
    let WorkerReloadEvent::RequestReload { req_id } = rx.try_recv().unwrap() else {
        panic!()
    };
    reload::settle_reload_request(&mut vm, req_id, &reload::ReloadResult::default(), &logs);
    let _ = vm.drain_microtasks();
    record(&mut vm, 3, 0, "globalThis.result");
    reload::clear_hot_reload_api();
    println!("\treturn true");
}

fn statuses() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let (tx, rx) = mpsc::channel();
    let logs = Mutex::new(Vec::new());
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), Arc::default()).unwrap();
    println!("pub fn test_tui_status_delivery() -> bool:");
    println!("\tvar w: FixedArray[u64, 10]=fixed_new()");
    let observe = |vm: &mut Vm, op: u32, arg: u64| {
        script(
            vm,
            r#"
          const s=hot.status();
          globalThis.statusValues=[
             +s.enabled,s.generation,+s.autoReload,
             ['auto','errors-only','off'].indexOf(s.overlay),
             ['idle','compiling','staged','waiting_for_match','applying','error'].indexOf(s.phase),
             +s.pendingContract,+s.pendingTs,+s.canRollback,s.reloadsInVm,
             s.lastError===null ? 4294967295 : 0
          ].join(',');
        "#,
        );
        let v = vm.get_global("statusValues");
        let s = ibex_vm::coerce::to_string_val(vm, v).unwrap();
        let fields: Vec<_> = s.split(',').map(|v| v.parse::<u64>().unwrap()).collect();
        let [
            enabled,
            generation,
            auto_flag,
            overlay,
            phase,
            contract_flag,
            ts,
            rollback,
            reloads,
            error,
        ] = fields[..]
        else {
            panic!("{s}")
        };
        println!(
            "\tif not tui_status_case(edit words: w.as_mut_slice(),op: {op},arg: {arg},enabled: {enabled},generation: {generation},auto_flag: {auto_flag},overlay: {overlay},phase: {phase},contract_flag: {contract_flag},ts: {ts},rollback: {rollback},reloads: {reloads},error: {error}): return false"
        );
        (auto_flag, overlay)
    };
    observe(&mut vm, 0, 1);
    reload::dispatch_reload_status(
        &mut vm,
        reload::ReloadStatus {
            enabled: true,
            generation: 87,
            auto_reload: false,
            overlay: OverlayMode::Off,
            phase: ReloadPhase::Error,
            pending_contract: true,
            pending_ts: true,
            can_rollback: true,
            reloads_in_vm: 21,
            last_error: Some(vec![]),
        },
        &logs,
    );
    observe(&mut vm, 2, 0);
    reload::set_hot_reload_visible_generation(&mut vm, 100);
    observe(&mut vm, 1, 100);
    for (tag, expr) in [
        (0, ""),
        (3, "true"),
        (1, "null"),
        (4, "0"),
        (2, "false"),
        (4, "''"),
        (0, "undefined"),
        (4, "{}"),
    ] {
        script(&mut vm, &format!("hot.setAutoReload({expr});"));
        let WorkerReloadEvent::SetAutoReload { enabled } = rx.try_recv().unwrap() else {
            panic!()
        };
        assert_eq!(observe(&mut vm, 3, tag).0, u64::from(enabled));
    }
    for (i, s) in ["auto", "errors-only", "off"].iter().enumerate() {
        script(&mut vm, &format!("hot.setOverlay('{s}');"));
        let WorkerReloadEvent::SetOverlay { mode } = rx.try_recv().unwrap() else {
            panic!()
        };
        assert_eq!(observe(&mut vm, 4, i as u64).1, mode as u64);
    }
    assert!(rx.try_recv().is_err());
    reload::clear_hot_reload_api();
    println!("\treturn true");
}

fn state_bag() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let (tx, _) = mpsc::channel();
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), Arc::default()).unwrap();
    println!("pub fn test_tui_hot_bag() -> bool:");
    for mask in 0..8 {
        let existing = mask & 1 != 0;
        let init_object = mask & 2 != 0;
        let migrate_object = mask & 4 != 0;
        let init = if init_object { "()=>1" } else { "null" };
        let migrate = if migrate_object { "()=>3" } else { "null" };
        if existing {
            script(&mut vm, &format!("hot.state('key{mask}',()=>2);"));
        }
        script(
            &mut vm,
            &format!(
                "try {{ globalThis.answer=hot.state('key{mask}',{init},{migrate}) }} catch(e) {{globalThis.answer=0}}"
            ),
        );
        let answer = vm.get_global("answer").as_f64().unwrap() as u32;
        println!(
            "\tif not tui_hot_bag_case(existing: {existing},init_object: {init_object},migrate_object: {migrate_object},answer: {answer}): return false"
        );
    }
    script(
        &mut vm,
        "
        try { hot.state('key1',null,()=>{throw 0}) } catch(e) {}
        globalThis.previous=hot.state('key1');
        globalThis.first=hot.state('retry',()=>undefined);
        globalThis.second=hot.state('retry',()=>23);
    ",
    );
    assert_eq!(vm.get_global("previous").as_f64(), Some(2.0));
    assert!(vm.get_global("first").is_undefined());
    assert_eq!(vm.get_global("second").as_f64(), Some(23.0));
    reload::clear_hot_reload_api();
    println!("\treturn true");
}

fn native_errors() {
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let (tx, _) = mpsc::channel();
    reload::install_hot_reload_api(&mut vm, false, tx, Arc::new(|| {}), Arc::default()).unwrap();
    println!("pub fn test_tui_native_errors() -> bool:");
    for (op, available, expression) in [
        (1, false, "hot.state('absent')"),
        (2, false, "hot.onCommit(1)"),
        (3, false, "hot.dispose(false)"),
        (5, false, "hot.onStatus(null)"),
        (12, false, "hot.setOverlay({toString(){throw 1}})"),
        (1, true, "hot.state('fresh',()=>1)"),
        (2, true, "hot.onCommit(()=>{})"),
        (3, true, "hot.dispose({})"),
        (5, true, "hot.onStatus({})"),
        (12, true, "hot.setOverlay('auto')"),
        (
            7,
            false,
            "hot.apply().then(undefined,e=>{globalThis.err=e.message})",
        ),
        (
            8,
            false,
            "hot.rollback().then(undefined,e=>{globalThis.err=e.message})",
        ),
        (
            14,
            false,
            "hot.resetKernel('t').then(undefined,e=>{globalThis.err=e.message})",
        ),
    ] {
        script(
            &mut vm,
            &format!(
                "globalThis.err=''; try {{ {expression}; }} catch(e) {{globalThis.err=e.message}}"
            ),
        );
        let _ = vm.drain_microtasks();
        let value = vm.get_global("err");
        let s = ibex_vm::coerce::to_string_val(&mut vm, value).unwrap();
        assert_eq!(available, s.is_empty(), "{expression}: {s}");
        println!(
            "\tif not tui_native_case(op: {op},available: {available},want: {}): return false",
            bytes(&s)
        );
    }
    reload::clear_hot_reload_api();
    let registry = Arc::new(KernelMetricsRegistry::default());
    let item = registry.entry("kernel");
    let (tx, _) = mpsc::channel();
    reload::install_hot_reload_api(&mut vm, true, tx, Arc::new(|| {}), registry).unwrap();
    for active in [false, true] {
        if active {
            item.set_vm_active(99);
        }
        script(&mut vm, "globalThis.mode=hot.kernels()[0].mode;");
        let value = vm.get_global("mode");
        let s = ibex_vm::coerce::to_string_val(&mut vm, value).unwrap();
        println!(
            "\tif not tui_native_mode(active: {active},want: {}): return false",
            bytes(&s)
        );
    }
    reload::clear_hot_reload_api();
    println!("\treturn true");
}

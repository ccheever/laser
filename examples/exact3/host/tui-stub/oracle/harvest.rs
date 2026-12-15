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
    rings();
    text();
    metrics();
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

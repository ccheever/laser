use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_WEB_EVENTS").unwrap()).unwrap();
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    vm.set_fuel_budget(1 << 30);
    for step in [0, 1, 63, 64, 65, 127, 128] {
        let start = vm.fuel_spent();
        poll_deadline(&mut vm, step).unwrap();
        writeln!(
            f,
            "@export_abi\npub fn test_ibx_poll_{step}() -> bool:\n\treturn ibx_poll({step})=={}",
            vm.fuel_spent() - start
        )
        .unwrap();
    }
    for (i, n) in [100, 0].into_iter().enumerate() {
        vm.set_fuel_budget(n);
        let _ = poll_deadline(&mut vm, 0);
        writeln!(f,"@export_abi\npub fn test_ibx_fault_{i}() -> bool:\n\treturn ibx_propagate(budget: {}, memory: {})=={}",vm.budget_exhausted(),vm.memory_exhausted(),contained_fault(&vm)).unwrap();
    }
    for (i, (once, remove)) in [(true, false), (false, false), (true, true)]
        .into_iter()
        .enumerate()
    {
        let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
        install_web_events(&mut vm).unwrap();
        let source = format!(
            "let n=0;let t=new EventTarget();function f(){{n++;}} if({remove})t.addEventListener('e',()=>t.removeEventListener('e',f));t.addEventListener('e',f,{{once:{once}}}); t.dispatchEvent(new Event('e'));t.dispatchEvent(new Event('e'));export const hits=n;"
        );
        let opts = ibex_compile::CompileOptions {
            return_module_namespace: true,
            ..Default::default()
        };
        let m = ibex_compile::compile_module_with_exports(&source, &opts).unwrap();
        let exp = vm.run_module(m).unwrap();
        let atom = vm.roots.atoms.intern("hits");
        let hits = get_prop_result(&mut vm, exp, atom, None)
            .unwrap()
            .as_f64()
            .unwrap() as u32;
        let action = match hits {
            0 => 0,
            1 => 2,
            2 => 1,
            _ => panic!(),
        };
        writeln!(f,"@export_abi\npub fn test_ibx_listener_{i}() -> bool:\n\treturn ibx_listener(live: {}, once: {once})=={action}",!remove).unwrap();
    }
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    let a = alloc_array(&mut vm, 6, ElementsKind::PackedValues).unwrap();
    array_push(&mut vm, a, Value::TRUE).unwrap();
    let cell = unsafe { &*(vm.heap.ptr_to_raw(a) as *const ArrayCell) };
    let backing =
        unsafe { (*(vm.heap.ptr_to_raw(cell.storage) as *const SmallValueArrayCell)).len };
    writeln!(f,"@export_abi\npub fn test_ibx_storage() -> bool:\n\treturn ibx_stored(length: {}, backing: {backing})=={}",array_len(&vm,a),stored_array_len(&vm,a)).unwrap();

    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    install_web_events(&mut vm).unwrap();
    let value = new_abort_signal(&mut vm, false, Value::UNDEFINED).unwrap();
    let signal = vm.push_root(value);
    for (i, reason) in [Value::TRUE, Value::FALSE].into_iter().enumerate() {
        let before = is_aborted(&mut vm, signal).unwrap();
        let arg = vm.push_root(reason);
        abort_signal(&mut vm, signal, arg).unwrap();
        let record = signal_record(&mut vm, signal).unwrap();
        let written = array_get(&vm, record, REASON_SLOT) == reason;
        writeln!(f,"@export_abi\npub fn test_ibx_signal_{i}() -> bool:\n\treturn (ibx_abort(done: 1, aborted: {before}, supplied: true)==2)=={written}").unwrap();
    }
}

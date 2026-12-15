use helpers::*;
use ibex_value::Value as JsValue;
use ibex_vm::{Vm, VmConfig};
pub fn inspect() -> Vec<String> {
    let mut vm = Vm::new(VmConfig::default()).unwrap();
    let mut out = Vec::new();
    let base = vm.roots.handles.len();
    let ctor = vm.get_global("Array");
    let root = vm.push_root(ctor);
    let s = alloc_str(&mut vm, "a\0λ").unwrap();
    let sr = vm.push_root(s);
    let ctor = vm.root_at(root);
    let s = vm.root_at(sr);
    let arr = construct_via_reflect(
        &mut vm,
        ctor,
        &[
            s,
            JsValue::NULL,
            JsValue::from_bool(true),
            JsValue::UNDEFINED,
            JsValue::from_f64(9.25),
        ],
    )
    .unwrap();
    let ar = vm.push_root(arr);
    let ctor = vm.root_at(root);
    let obj = construct_via_reflect(&mut vm, ctor, &[]).unwrap();
    let r = vm.push_root(obj);
    let arr = vm.root_at(ar);
    set_prop(&mut vm, r, "list", arr).unwrap();
    for (key, val) in [
        ("str", vm.root_at(sr)),
        ("nil", JsValue::NULL),
        ("yes", JsValue::from_bool(true)),
        ("no", JsValue::from_bool(false)),
        ("n", JsValue::from_f64(4.5)),
        ("negative", JsValue::from_f64(-1.0)),
        ("inf", JsValue::from_f64(f64::INFINITY)),
        ("big", JsValue::from_f64(1.0e21)),
    ] {
        set_prop(&mut vm, r, key, val).unwrap();
    }
    for obj in [Some(r), None] {
        for key in [
            "list", "nil", "missing", "n", "negative", "inf", "big", "str", "yes", "no",
        ] {
            let get = |v: &Vm| obj.map_or(JsValue::NULL, |r| v.root_at(r));
            let val = get(&vm);
            out.push(format!("{:?}", opt_str_prop(&mut vm, val, key).unwrap()));
            let val = get(&vm);
            out.push(format!("{:?}", opt_usize_prop(&mut vm, val, key)));
            let val = get(&vm);
            out.push(format!("{:?}", opt_bool_prop(&mut vm, val, key)));
            let val = get(&vm);
            out.push(format!(
                "{:?}",
                opt_str_array_prop(&mut vm, val, key).unwrap()
            ));
        }
    }
    for v in [vec![], vec![0, 255, 1, 3], vec![7; 4096]] {
        let a = alloc_u8_array(&mut vm, v).unwrap();
        out.push(format!("{:?}", read_bytes_val(&vm, a)));
    }
    let list = vm.root_at(ar);
    out.push(format!("{:?}", read_bytes_val(&vm, list)));
    out.push(format!("{:?}", read_bytes_val(&vm, JsValue::NULL)));
    let err = make_err(&mut vm, "bad");
    out.push(vm.format_value(err));
    out.push(format!(
        "{}",
        construct_via_reflect(&mut vm, JsValue::NULL, &[]).is_err()
    ));
    out.push(format!("{}", vm.roots.handles.len() - base));
    vm.pop_roots(base);
    out
}
pub fn policy(
    address: std::net::SocketAddr,
    allow: bool,
    origins: &[String],
    hosts: &[String],
    queries: &[Option<&str>],
) -> Vec<(bool, bool)> {
    let p = build_security_policy("EXAMPLE", address, allow, origins, hosts);
    queries
        .iter()
        .map(|q| (p.host_allowed(*q), p.ws_origin_allowed(*q)))
        .collect()
}
pub fn extract(s: &str) -> Option<String> {
    extract_authority_from_origin(s)
}

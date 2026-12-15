use super::*;
use std::io::Write;
fn options(src: &str) -> (Vm, JsValue) {
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    let opts = ibex_compile::CompileOptions {
        return_module_namespace: true,
        ..Default::default()
    };
    let module = ibex_compile::compile_module_with_exports(src, &opts).unwrap();
    let exports = vm.run_module(module).unwrap();
    (vm, exports)
}
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_INTL").unwrap()).unwrap();
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    for (i, s) in ["full", "long", "medium", "short", "tiny", ""]
        .into_iter()
        .enumerate()
    {
        let tag = match parse_style_length(&mut vm, s) {
            Ok(StyleLength::Full) => 1,
            Ok(StyleLength::Long) => 2,
            Ok(StyleLength::Medium) => 3,
            Ok(StyleLength::Short) => 4,
            Err(_) => 0,
        };
        writeln!(f,"@export_abi\npub fn test_ibx_style_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_style(b{s:?})=={tag}").unwrap();
    }
    for (i, code) in ["usd", "EUR", "XyZ", "z0x", "", "U", "LONG"]
        .into_iter()
        .enumerate()
    {
        let (mut vm, obj) = options(&format!(
            "export const style='currency'; export const currency='{code}';"
        ));
        let r = vm.push_root(obj);
        let ok = parse_number_options(&mut vm, r).is_ok();
        writeln!(f,"@export_abi\npub fn test_ibx_currency_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_currency(b{code:?})=={ok}").unwrap();
    }
    for (i, x) in [0_f64, -1., 21., 21.5, 2.75, 22., f64::NAN, f64::INFINITY]
        .into_iter()
        .enumerate()
    {
        let expr = if x.is_infinite() {
            "Infinity".into()
        } else {
            x.to_string()
        };
        let (mut vm, obj) = options(&format!("export const digits={expr};"));
        let n = read_opt_u8(&mut vm, obj, "digits")
            .ok()
            .flatten()
            .map(u32::from)
            .unwrap_or(256);
        writeln!(
            f,
            "@export_abi\npub fn test_ibx_fraction_{i}() -> bool:\n\treturn ibx_fraction({})=={n}",
            x.to_bits()
        )
        .unwrap();
    }
}

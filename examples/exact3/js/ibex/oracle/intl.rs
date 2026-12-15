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

    for (i, (key, g, extras, word)) in [
        ("notation", 1, "", "standard"),
        ("notation", 1, "", "compact"),
        ("notation", 1, "", "cost"),
        (
            "compactDisplay",
            2,
            "export const notation='compact';",
            "short",
        ),
        (
            "compactDisplay",
            2,
            "export const notation='compact';",
            "long",
        ),
        ("style", 3, "", "decimal"),
        ("style", 3, "", "percent"),
        ("style", 3, "export const currency='EUR';", "currency"),
        (
            "currencyDisplay",
            4,
            "export const style='currency', currency='EUR';",
            "narrowSymbol",
        ),
        (
            "currencyDisplay",
            4,
            "export const style='currency', currency='EUR';",
            "code",
        ),
        (
            "currencyDisplay",
            4,
            "export const style='currency', currency='EUR';",
            "symbol",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut vm, obj) = options(&format!("{extras} export const {key}='{word}';"));
        let r = vm.push_root(obj);
        let tag = match parse_number_options(&mut vm, r) {
            Err(_) => 0,
            Ok(o) => match g {
                1 => {
                    if matches!(o.notation, NumberNotation::Standard) {
                        1
                    } else {
                        2
                    }
                }
                2 => {
                    if matches!(o.notation, NumberNotation::CompactShort) {
                        1
                    } else {
                        2
                    }
                }
                3 => match o.style {
                    NumberStyle::Decimal => 1,
                    NumberStyle::Percent => 2,
                    _ => 3,
                },
                _ => match o.style {
                    NumberStyle::Currency { display, .. } => match display {
                        CurrencyDisplay::Symbol => 1,
                        CurrencyDisplay::NarrowSymbol => 2,
                        _ => 3,
                    },
                    _ => panic!(),
                },
            },
        };
        writeln!(f,"@export_abi\npub fn test_ibx_opt_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_option({g},true,b{word:?})=={tag}").unwrap();
    }
    for (i, (value, tag, payload)) in [
        ("null", 1, 0),
        ("NaN", 2, f64::NAN.to_bits()),
        ("-0", 2, (-0_f64).to_bits()),
        ("Infinity", 2, f64::INFINITY.to_bits()),
        ("''", 3, 0),
        ("'a'", 3, 1),
        ("{}", 4, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut vm, obj) = options(&format!("export const b={value};"));
        let yes = read_opt_bool(&mut vm, obj, "b").unwrap().unwrap();
        writeln!(f,"@export_abi\npub fn test_ibx_truth_{i}() -> bool:\n\treturn ibx_truth({tag},{payload})=={yes}").unwrap();
    }
    for (a, b) in [(3, 2), (3, 3), (3, 4)] {
        let (mut vm, obj) = options(&format!(
            "export const minimumFractionDigits={a}, maximumFractionDigits={b};"
        ));
        let r = vm.push_root(obj);
        let ok = parse_number_options(&mut vm, r).is_ok();
        writeln!(f,"@export_abi\npub fn test_ibx_pair_{b}() -> bool:\n\treturn ibx_digits(minimum: {a},maximum: {b})=={ok}").unwrap();
    }
}

#[test]
fn locale_inputs() {
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    let text = JsValue::from_string(vm.alloc_str("de-DE").unwrap());
    assert_eq!(read_locale_arg(&vm,&[text]),"de-DE");
    assert_eq!(read_locale_arg(&vm,&[]),"en-US");
    assert_eq!(read_locale_arg(&vm,&[JsValue::UNDEFINED]),"en-US");
}

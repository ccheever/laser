use super::*;
use laser_emit_c::emit_module;
use signatures::{check_js, kernel_module};
fn app_module(
    raw: &str, scripts: &[Sig], entry: Option<&str>,
) -> Result<(laser_ir::IrModule, Vec<String>, Vec<Sig>)> {
    let header = signatures::import(raw)?.ok_or("missing TypeScript import")?;
    signatures::app_module(&header, scripts, entry, &kernels::Kernels::default())
}
fn emit_script_caller(app: &laser_ir::IrModule) -> String {
    super::emit_script_caller(app, signatures::SCRIPT, &Default::default()).unwrap()
}
fn scripts(dts: &str) -> Result<Vec<Sig>> {
    signatures::scripts(dts, None)
}

const KERNEL: &str = include_str!("../../../../examples/scripting/kernel.lsrk");
const APP: &str = include_str!("../../../../examples/scripting/app.lsrk");
const API: &str = "export declare function record(data: Uint8Array, needle: number): number;\nexport declare function width(): number;";

#[test]
fn script_signatures_check_erased_js_and_declarations() {
    let scripts = scripts(API).unwrap();
    assert!(
        check_js(
            &scripts,
            "export function record(data, needle) {\nexport function width() { return 1; }"
        )
        .is_ok()
    );
    for js in [
        "",
        "export function record(data, needle) {",
        "export function record(needle, data) {\nexport function width() {",
    ] {
        assert!(check_js(&scripts, js).is_err());
    }
}

#[test]
fn rejects_non_positional_types_and_ambiguous_declarations() {
    for params in [
        "this: number, x: number",
        "x?: number",
        "x: string",
        "x: number, x: number",
        "x: Uint8Array, y: Uint8Array",
        "...args: number[]",
        "x: number | string",
        "x: Uint32Array",
    ] {
        assert!(
            scripts(&format!("export declare function f({params}): number;")).is_err(),
            "{params}"
        );
    }
    for src in [
        format!("{API}\n{API}"),
        API.replace("number;", "Promise<number>;"),
        API.replace("width()", "width<T>()"),
        API.replace("export declare", "declare"),
    ] {
        assert!(scripts(&src).is_err(), "{src}");
    }
}

#[test]
fn generated_c_carries_context_only_in_app() {
    let scripts = scripts(API).unwrap();
    let (m, names, entries) = app_module(APP, &scripts, None).unwrap();
    let c = emit_script_caller(&m);
    assert!(c.contains("laser_app_observe(void *laser_ctx, LaserSliceU8"));
    for name in ["record", "width", "update"] {
        assert!(c.contains(&format!("= laser_app_{name}(laser_ctx, ")));
    }
    let (kernel, exports) = kernel_module(KERNEL).unwrap();
    let native = emit_module(&kernel, EmitOptions::default());
    assert!(!native.c_source.contains("laser_ctx") && !native.c_header.contains("laser_ctx"));
    let ts = generate::typescript(&exports, "kernel", "");
    assert!(ts.contains("count_byte(data: Uint8Array, needle: number): number"));
    let host = generate::rust(&exports, &scripts, &names, &entries);
    assert!(host.contains("pub fn k_observe") && host.contains("pub fn ts_record"));
    let ts_only = generate::rust(&exports, &scripts, &[], &[]);
    assert!(!ts_only.contains("laser_app_"));
}

#[test]
fn rejects_unclear_effects_and_non_original_loans() {
    let api = scripts(API).unwrap();
    for src in [
        APP.replace("record, width", "record, width, absent"),
        APP.replace("record, width", "record, width, width"),
        APP.replace("record, width", "record"),
        APP.replace("let count=", "facets no_gc\n\tlet count="),
        APP.replace("return record", "facets no_gc\n\treturn record"),
        APP.replace("needle: value", "missing: value"),
        APP.replace(
            "return record(data: bytes",
            "let portion=bytes.tail(1)\n\treturn record(data: portion",
        ),
    ] {
        assert!(app_module(&src, &api, None).is_err(), "{src}");
    }
    for src in [
        KERNEL.replace("facets no_gc, fuel", "facets fuel"),
        KERNEL.replace("Slice[u8]", "MutSlice[u8]"),
        format!("{KERNEL}\nfn extra(value: u32) -> u32:\n\treturn value\n"),
    ] {
        assert!(kernel_module(&src).is_err(), "{src}");
    }
}

#[test]
fn user_parameter_names_cannot_shadow_context() {
    let api = scripts(&API.replace("data:", "laser_ctx:")).unwrap();
    let src = APP
        .replace("bytes", "laser_ctx")
        .replace("data:", "laser_ctx:");
    let (app, _, _) = app_module(&src, &api, None).unwrap();
    let c = emit_script_caller(&app);
    assert!(c.contains("laser_app_observe(void *laser_ctx, LaserSliceU8 l_0,"));
    assert!(!c.contains("LaserSliceU8 laser_ctx"));
    assert!(c.contains("laser_app_record(laser_ctx, _ca_"));
}

#[test]
fn only_imported_functions_cross_the_executable_boundary() {
    let types = "export declare const version = 42;\nexport declare const measure: (n: number) => number;\nexport declare function render(): string;";
    let api = signatures::scripts(types, Some(&["measure"])).unwrap();
    assert_eq!(api.len(), 1);
    assert!(check_js(&api, "export const measure = (n) => n + 1;").is_ok());
    assert!(check_js(&api, "export const measure = (other) => other;").is_err());
    for name in ["missing", "version", "render", "meas"] {
        assert!(signatures::scripts(types, Some(&[name])).is_err(), "{name}");
    }
    assert!(scripts(types).is_err());
}

#[test]
fn program_entries_need_no_abi_annotation_and_import_named_scripts() {
    let raw = "// input from stdin\nfrom \"totals.ts\" import width\n\npub fn main() -> u32:\n\treturn width()\n";
    assert_eq!(signatures::import(raw).unwrap().unwrap().script.file, "totals.ts");
    let (module, _, entries) = app_module(raw, &scripts(API).unwrap(), Some("main")).unwrap();
    assert_eq!(entries[0].name, "main");
    assert!(emit_script_caller(&module).contains("laser_app_width(laser_ctx, "));
    assert!(app_module(raw, &scripts(API).unwrap(), None).is_err());
    for name in ["../x.ts", "a/b.ts", "-x.ts", "a.js", ".ts", "a\\b.ts"] {
        assert!(signatures::import(&raw.replace("totals.ts", name)).is_err());
    }
    let raw = "pub fn main(x: u32) -> u32:\n\treturn x+1\n";
    assert!(signatures::standalone(raw, "main").is_ok());
    assert!(signatures::standalone(raw, "missing").is_err());
    assert!(signatures::standalone(&raw.replace("pub ", ""), "main").is_err());
}

#[test]
fn native_effects_are_scoped_to_closed_modules_and_claiming_exports() {
    let src = "@export_abi
pub fn dec(n: u32) -> u32:
  facets no_gc
  certify no_trap, no_alloc
  requires n>0
  return n-1
";
    let check = |src: &str, guard| -> Result<String> {
        let (kernel, _) = kernel_module(src)?;
        let mut checks = native::NativeChecks::default();
        checks.prepare("kernel.lsrk", &kernel, guard)?;
        Ok(checks.field())
    };
    let meta = check(src, false).unwrap();
    assert!(meta.contains(r#""runtime_checks":"retained""#));
    assert!(meta.contains(r#""symbol":"dec","obligations_proved":["no_alloc","no_trap"]"#));
    assert!(
        check(src, true)
            .unwrap_err()
            .to_string()
            .contains("--guard-sums")
    );
    assert!(check(KERNEL, true).unwrap().is_empty());
    let helper = "fn append(edit data: Arena[u32], n: u32) -> bool:
  facets no_gc
  return data.push(n)
fn indirect(edit data: Arena[u32], n: u32) -> bool:
  facets no_gc
  return append(edit data: data, n:)
";
    for line in ["return data.push", "return append"] {
        let claim = helper.replace(line, &format!("certify no_alloc\n  {line}"));
        let err = check(&format!("{claim}{src}"), false).unwrap_err();
        assert!(err.to_string().contains("failed certify no_alloc"), "{err}");
    }
    for line in ["return record", "let count="] {
        let claimed = APP.replace(line, &format!("certify no_alloc\n\t{line}"));
        assert!(app_module(&claimed, &scripts(API).unwrap(), None).is_err());
    }
}

#[test]
fn import_flat_records_from_script_or_kernel_with_the_same_layout() {
    use records::{ModuleTypes, shapes};
    let script =
        "export declare function search(data: Uint8Array, window: TextRange, needle: number): Hit;";
    let declarations = "export interface TextRange {\n    start: number;\n    end: number;\n}\nexport type Hit = {\n    index: number;\n    found: boolean;\n};";
    let local = scripts(&format!("{declarations}\n{script}")).unwrap();
    let (_, exports) = kernel_module(include_str!(
        "../../../../examples/script_ranges/kernel.lsrk"
    ))
    .unwrap();
    let mut types = ModuleTypes::new();
    for s in shapes(&exports) {
        types.insert(("kernel".into(), s.name.clone()), s.clone());
    }
    let caller = include_str!("../../../../examples/script_ranges/app.lsrk");
    for module in ["./kernel", "./kernel.lsrk"] {
        let dts = format!("import {{ type TextRange, type Hit }} from \"{module}\";\n{script}");
        let api = signatures::script_api(&dts, None, &types).unwrap();
        assert_eq!(api[0].ret, local[0].ret);
        assert_eq!(api[0].params, local[0].params);
        let (m, _, _) = app_module(caller, &api, Some("main")).unwrap();
        assert_eq!(m.records[0].name, "TextRange");
        assert_eq!(m.records[1].name, "Hit");
        assert!(
            emit_script_caller(&m).contains(
                "laser_app_search(void *, LaserSliceU8, TextRange, uint32_t, Hit *out_ret)"
            )
        );
        assert!(api[0].check_cli().is_err());
    }
    let shadow = caller.replace("@export_abi", "record Hit:\n\tother: u32\n\n@export_abi");
    assert!(app_module(&shadow, &local, Some("main")).is_err());
    let ts = generate::typescript(&exports, "kernel", "");
    assert!(ts.contains("found: boolean;"));
    assert!(ts.contains("window: TextRange, needle: number): Hit"));
}

#[test]
fn unsupported_record_declarations_never_fall_back_to_numbers() {
    let field = "    start: number;";
    let good = format!(
        "export interface Window {{\n{field}\n}}\nexport declare function f(p: Window): Window;"
    );
    assert!(scripts(&good).is_ok());
    for bad in [
        "",
        "    start?: number;",
        "    start: string;",
        "    start: Uint8Array;",
        "    start: Window;",
        "    start: number | boolean;",
        "    get start(): number;",
        "    start: number;\n    start: number;",
    ] {
        assert!(scripts(&good.replace(field, bad)).is_err(), "{bad}");
    }
    assert!(scripts(&format!("interface Window {{\n{field}\n}}\n{good}")).is_err());
    assert!(scripts("export declare function f(x: number): Uint8Array;").is_err());
    for ty in ["u8", "u64", "Slice[u8]", "Arena[u32]"] {
        let src = format!(
            "record Row:\n  item: {ty}\n@export_abi\npub fn echo(x: Row) -> Row:\n  facets no_gc\n  return x\n"
        );
        assert!(kernel_module(&src).is_err(), "{ty}");
    }
}

#[test]
fn record_signatures_follow_the_native_passing_rule_on_both_sides() {
    for n in [1, 3, 4, 5, 8] {
        let fields = (0..n)
            .map(|i| format!("    f{i}: number;\n"))
            .collect::<String>();
        let api = scripts(&format!(
            "type Row = {{\n{fields}}};\nexport declare function take(value: Row): Row;"
        ))
        .unwrap();
        let k = "from \"main.ts\" import take\n@export_abi\npub fn pass(value: Row) -> Row:\n  return take(value:)\n";
        let (m, names, entries) = app_module(k, &api, None).unwrap();
        let c = emit_script_caller(&m);
        let rs = generate::rust(&[], &api, &names, &entries);
        assert_eq!(c.contains("const Row"), n > 4, "{n}");
        assert_eq!(rs.contains("a0:*const records::Row"), n > 4, "{n}");
        assert_eq!(rs.contains("let a0=a0.read()"), n > 4, "{n}");
        assert!(rs.contains("out:*mut records::Row"));
    }
}

#[test]
fn script_declarations_do_not_change_the_meaning_of_an_existing_name() {
    for def in [
        "export interface Uint8Array {\n    flag: boolean;\n}",
        "type Uint8Array = number;",
        "import type { Row as Uint8Array } from \"./other\";",
        "export declare class Uint8Array {\n    flag: boolean;\n}",
    ] {
        assert!(
            signatures::scripts(&format!("{def}\n{API}"), Some(&["record"])).is_err(),
            "{def}"
        );
    }
    let types = "interface Row {\n    n: number;\n}\ninterface Row extends Base {\n    y: boolean;\n}\nexport declare function f(r: Row): number;";
    assert!(signatures::scripts(types, Some(&["f"])).is_err());
    let unrelated = format!("export type Rows = {{\n    x: number;\n}}[];\n{API}");
    assert!(signatures::scripts(&unrelated, Some(&["record"])).is_ok());
    assert!(kernel_module(&KERNEL.replace("count_byte", "globalThis")).is_err());
}

#[test]
fn copyable_constructor_and_local_call_types_are_checked_before_c_emission() {
    let source = include_str!("../../../../examples/script_ranges/kernel.lsrk");
    assert!(kernel_module(&source.replace("start:, end:", "end:, start:")).is_ok());
    for (before, after) in [
        ("start:, end:", "start:, end: true"),
        ("start:, end:", "end:, end:"),
        ("found: false", "found: 1"),
        ("window:, needle:", "window:, needle: true"),
    ] {
        assert!(source.contains(before));
        assert!(
            kernel_module(&source.replace(before, after)).is_err(),
            "{after}"
        );
    }
}

// @ref LLP 0034.002#checking-mixed-programs — report the authored statement,
// not the position in an import-free copy of the K source.
#[test]
fn script_errors_and_formatting_preserve_the_k_prefix() {
    use laser_syntax::compact::Layout;
    let src = format!("// μέτρηση\r\n\r\n{}", APP.replace('\n', "\r\n"));
    let api = scripts(API).unwrap();
    let prefix = src.split_once("fn update").unwrap().0;
    let (before, _, _) = app_module(&src, &api, Some("observe")).unwrap();
    for layout in [Layout::Compact, Layout::Readable, Layout::Spaces] {
        let pretty = format_k(&src, layout).unwrap();
        assert!(pretty.starts_with(prefix));
        assert_eq!(format_k(&pretty, layout).unwrap(), pretty);
        let (after, _, _) = app_module(&pretty, &api, Some("observe")).unwrap();
        assert_eq!(emit_script_caller(&before), emit_script_caller(&after));
    }
    for bad in [", width", "record, record", "record, ../other", "record, *"] {
        assert!(format_k(&src.replace("record, width", bad), Layout::Compact).is_err());
    }
    let syntax = src.replace("let count=", "let =");
    let err = app_module(&syntax, &api, Some("observe")).err().unwrap();
    assert!(err.to_string().starts_with("K line 10: [LSR0002]"), "{err}");
    let bad = src.replace("needle: value", "needle: false");
    let err = app_module(&bad, &api, Some("observe")).err().unwrap();
    let text = check::in_file("tasks.lsrk", err).to_string();
    assert!(text.contains("tasks.lsrk:6:2: [LSR0105]"), "{text}");
    assert!(
        text.contains("argument `needle` of `record`: expected `u32`, found `bool`"),
        "{text}"
    );
}

#[test]
fn author_sees_signature_names_across_local_and_imported_calls() {
    let script = scripts("export interface Window {\n    end: number;\n}\nexport declare function search(data: Uint8Array, window: Window): number;").unwrap();
    let src = "from \"main.ts\" import search\nrecord Other:\n\tend: u32\npub fn main(data: Slice[u8]) -> u32:\n\tlet x=Other(end: 0)\n\treturn search(data:, window: x)\n";
    let error = |s: &str| {
        app_module(s, &script, Some("main"))
            .err()
            .unwrap()
            .to_string()
    };
    assert!(error(src).contains("argument `window` of `search`: expected `Window`, found `Other`"));
    assert!(
        error(&src.replace("end: 0", "end: true"))
            .contains("field `end`: expected `u32`, found `bool`")
    );
    assert!(
        error(&src.replace("data:, window: x", ""))
            .contains("search(data: Slice[u8], window: Window)")
    );
    let local =
        "fn read(x: u32) -> u32:\n\treturn x\npub fn main() -> u32:\n\treturn read(x: false)\n";
    let err = signatures::standalone(local, "main")
        .err()
        .unwrap()
        .to_string();
    assert!(
        err.contains("argument `x` of `read`: expected `u32`, found `bool`"),
        "{err}"
    );
}

#[test]
#[ignore = "requires tsc and Lean, no Ibex3 SDK or linker"]
fn checked_mixed_graph_is_ready_before_emission() {
    use program::{Action, Options, Plan, Scratch};
    let dir = Scratch::new(&std::env::temp_dir()).unwrap();
    let d = dir.path();
    let kernel = include_str!("../../../../examples/script_ranges/kernel.lsrk");
    let script = include_str!("../../../../examples/script_ranges/main.ts");
    let app = include_str!("../../../../examples/script_ranges/app.lsrk");
    fs::write(d.join("kernel.lsrk"), kernel).unwrap();
    fs::write(d.join("main.ts"), script).unwrap();
    fs::write(d.join("app.lsrk"), app).unwrap();
    let prepare = |name: &str, action| -> Result<String> {
        let scratch = Scratch::new(d)?;
        let mut args = vec![d.join(name).display().to_string()];
        if action == Action::Build {
            args.extend(["--exe".into(), "unused".into()]);
        }
        let options = Options::parse(&args, action)?;
        let Plan::Script(g) = options.prepare(scratch.path())? else {
            panic!("missing script")
        };
        for product in [
            "kernel.o",
            "m0_kernel.o",
            "app.o",
            "liblaser_bridge.a",
            "main.ibc",
            "launcher.rs",
            "program",
        ] {
            assert!(!scratch.path().join(product).exists(), "{product}");
        }
        Ok(g.schema)
    };
    for name in ["main.ts", "app.lsrk"] {
        let api = prepare(name, Action::Check).unwrap();
        assert_eq!(api, prepare(name, Action::Build).unwrap());
        assert!(
            api.contains("\"native_certification\"") && api.contains("\"record\":\"TextRange\"")
        );
        assert_eq!(api.contains("\"kind\":\"caller\""), name == "app.lsrk");
    }
    for action in [Action::Check, Action::Build] {
        fs::write(
            d.join("main.ts"),
            script.replace("window, needle);", "window, true);"),
        )
        .unwrap();
        let e = prepare("app.lsrk", action).unwrap_err().to_string();
        assert!(e.contains("main.ts:4:") && e.contains("TS2345"), "{e}");
        fs::write(d.join("main.ts"), script).unwrap();
        fs::write(
            d.join("kernel.lsrk"),
            kernel.replace("window.end>data.len", "window.end>4294967295"),
        )
        .unwrap();
        assert!(
            prepare("main.ts", action)
                .unwrap_err()
                .to_string()
                .contains("failed certify")
        );
        fs::write(d.join("kernel.lsrk"), kernel).unwrap();
    }
    fs::remove_file(d.join("kernel.lsrk")).unwrap();
    fs::write(
        d.join("kernel.ts"),
        include_str!("../../../../examples/script_ranges/typescript/kernel.ts"),
    )
    .unwrap();
    let api = prepare("app.lsrk", Action::Check).unwrap();
    assert!(api.contains("\"symbol\":\"search\"") && !api.contains("\"kind\":\"kernel\""));
}

#[test]
fn native_only_exports_stay_checked_but_out_of_script_bindings() {
    let native = "@export_abi
fn store(edit dst: Slice[u64], x: u32) -> u32:
  facets no_gc
  certify no_alloc
  if dst.len>0: dst[0]=as_u64(x)
  return x
";
    let visible = "@export_abi
fn dec(x: u32) -> u32:
  facets no_gc
  certify no_trap
  requires x>0
  return x-1
pub fn read(x: u32) -> u32:
  facets no_gc
  if x==0: return 0
  return dec(x:)
";
    let source = format!("{native}{visible}");
    let (m, api) = kernel_module(&source).unwrap();
    assert_eq!(api.len(), 1);
    assert_eq!(api[0].name, "read");
    assert_eq!(m.functions.len(), 3);
    assert!(m.functions.iter().all(|f| f.export_abi == (f.name == "read")));
    let ts = generate::typescript(&api, "kernel", "");
    assert!(!ts.contains("store") && !ts.contains("dec"));
    let mut checks = native::NativeChecks::default();
    checks.prepare("kernel.lsrk", &m, false).unwrap();
    assert!(checks.field().contains(r#""exports":[]"#));
    let (bad, _) = kernel_module(&source.replace("  requires x>0\n", "")).unwrap();
    assert!(native::NativeChecks::default()
        .prepare("kernel.lsrk", &bad, false)
        .unwrap_err()
        .to_string()
        .contains("no_trap"));
    assert!(kernel_module(native).err().unwrap().to_string().contains("public K"));
    assert!(kernel_module(&source.replace("fn store", "pub fn store")).is_err());
    assert!(kernel_module(&source.replacen("  facets no_gc\n", "", 1)).is_err());
    assert!(signatures::standalone(visible, "dec").is_ok());
}

#[test]
fn private_byte_tables_are_read_only_in_script_kernels() {
    let src = r#"const BYTES: Slice[u8]=b"\xff\0"
fn write(edit bytes: Slice[u8]) -> u32:
  facets no_gc
  bytes[0]=7
  return 0
pub fn read() -> u32:
  facets no_gc
  return as_u32(BYTES[0])
"#;
    let (kernel, api) = kernel_module(src).unwrap();
    assert_eq!(api.len(), 1);
    assert!(kernel.imported_roms.is_empty());
    assert!(!generate::typescript(&api, "kernel", "").contains("BYTES"));
    for body in [
        "BYTES[0]=7\n  return 0",
        "var dst=BYTES\n  dst[0]=7\n  return 0",
        "return write(edit bytes: BYTES)",
    ] {
        assert!(kernel_module(&src.replace("return as_u32(BYTES[0])", body)).is_err());
    }
}

// @ref LLP 0034.002#mixed-imports-in-k-callers — exercise both ABIs in
// the same local helper, with a provider invisible to the script.
#[test]
fn mixed_siblings_keep_their_own_prototypes_and_original_positions() {
    use laser_syntax::compact::{self, Layout};
    let tmp = program::Scratch::new(&std::env::temp_dir()).unwrap();
    let dir = tmp.path();
    let provider = "pub fn tail(data: Slice[u8]) -> u32:\n\tfacets no_gc\n\tcertify no_alloc\n\treturn data.len\npub fn large(x: u64) -> u64:\n\tfacets no_gc\n\treturn x\n";
    fs::write(dir.join("rules.lsrk"), provider).unwrap();
    let script = scripts("export declare function bonus(data: Uint8Array): number;").unwrap();
    let k = "from \"rules.lsrk\" import tail // directly";
    let ts = "from \"rules.ts\" import bonus";
    let body = "fn both(data: Slice[u8]) -> u32:\n\tlet n=bonus(data:)\n\treturn n+tail(data:)\npub fn main(data: Slice[u8]) -> u32:\n\treturn both(data:)\n";
    let source = |a, b| format!("// π\n{a}\n// gap\n{b}\n\n{body}").replace('\n', "\r\n");
    let src = source(k, ts);
    let imports = signatures::import(&src).unwrap().unwrap();
    let kernels = kernels::prepare(
        dir,
        &[],
        &imports.native,
        true,
        false,
        &mut NativeChecks::default(),
    )
    .unwrap();
    assert!(kernels.roots.is_empty());
    let prefixes = kernels.prefixes();
    let app = |text: &str| -> Result<laser_ir::IrModule> {
        let header = signatures::import(text)?.unwrap();
        let (app, callbacks, _) = super::app_module(&header, &script, Some("main"), &kernels)?;
        assert_eq!(callbacks, ["bonus"]);
        Ok(app)
    };
    let render = |text: &str| {
        let m = app(text).unwrap();
        super::emit_script_caller(&m, signatures::SCRIPT, &prefixes).unwrap()
    };
    let c = render(&src);
    assert_eq!(c, render(&source(ts, k)));
    assert!(c.contains("laser_app_bonus(laser_ctx, "));
    assert!(c.contains("laser_app_both(laser_ctx, "));
    assert!(c.contains("laser_provider_0_tail("));
    assert!(!c.contains("laser_provider_0_tail(void *"));
    assert!(!c.contains("laser_provider_0_tail(laser_ctx"));
    assert!(
        super::emit_script_caller(&app(&src).unwrap(), signatures::SCRIPT, &Default::default())
            .is_err()
    );

    let mut malformed = app(&src).unwrap();
    malformed.imported_fns.retain(|f| f.name != "tail");
    let err = super::emit_script_caller(&malformed, signatures::SCRIPT, &prefixes).unwrap_err();
    assert!(err.contains("unbound imported call tail"), "{err}");

    // Compile the consuming translation unit against the *defining*
    // module's header. A hidden extra context argument must fail here.
    let module = kernels.provider("rules").unwrap();
    let bundle = laser_emit_c::emit::emit_linked_kernel(module, &prefixes).unwrap();
    fs::write(dir.join("laser_rt.h"), laser_emit_c::LASER_RT_H).unwrap();
    fs::write(dir.join("rules.h"), bundle.c_header).unwrap();
    let compatible = |text: &str| {
        fs::write(dir.join("app.c"), text).unwrap();
        Command::new("clang")
            .current_dir(dir)
            .args(["-std=c11", "-fsyntax-only", "-include", "rules.h", "app.c"])
            .output()
            .unwrap()
    };
    let out = compatible(&c);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !compatible(&c.replace("laser_provider_0_tail(", "laser_provider_0_tail(void *, "))
            .status
            .success()
    );

    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let pretty = format_k(&src, layout).unwrap();
        assert_eq!(format_k(&pretty, layout).unwrap(), pretty);
        assert!(pretty.starts_with(&src[..src.find("fn both").unwrap()]));
        assert_eq!(render(&pretty), c);
    }
    let bad = src.replace("tail(data:)", "tail(data: false)");
    assert!(app(&bad).unwrap_err().to_string().contains(":8:2:"));
    for bad in [
        src.replace("import tail", "import bonus"),
        src.replace("import tail", "import tail, large"),
        src.replace("import tail", "import private"),
        src.replace(
            "import bonus",
            "import bonus\nfrom \"other.ts\" import twice",
        ),
        src.replace("tail(data:)", "tail(data: data[0..<1])"),
        src.replace("fn both", "fn tail"),
    ] {
        assert!(app(&bad).is_err(), "{bad}");
    }
    assert!(compact::lower_native_module(&src).is_err());
}

#[test]
fn script_import_keyword_is_still_a_local_name() {
    let src = "from \"main.ts\" import width\npub fn main() -> u32:\n\tvar from: u32=0\n\tfrom+=width()\n\treturn from\n";
    app_module(src, &scripts(API).unwrap(), Some("main")).unwrap();
    let late = format!("{src}from \"other.lsrk\" import extra\n");
    let err = app_module(&late, &scripts(API).unwrap(), Some("main"))
        .err()
        .expect("late import");
    assert!(
        err.to_string()
            .contains("place imports before all declarations")
    );
}

// @ref LLP 0034.002#several-byte-views-in-a-native-call — keep the one
// original loan on callbacks and CLI entries even when a kernel takes eight.
#[test]
fn only_kernels_accept_multiple_byte_views() {
    let pair = "pub fn pair(a: Slice[u8], b: Slice[u8]) -> u32:\n\tfacets no_gc\n\treturn a.len+%b.len\n";
    let (module, exports) = kernel_module(pair).unwrap();
    let mut schema = Schema::default();
    schema.add("pair", "kernel", &exports, Buffers::Snapshot);
    let json = schema.json(Buffers::Snapshot, &NativeChecks::default());
    assert!(json.contains("\"abi\":3"), "{json}");
    assert_eq!(json.matches("borrowed-call").count(), 2);
    assert!(signatures::standalone(pair, "pair").is_err());
    assert!(signatures::project_entry(&module, "pair").is_err());
    let caller = "from \"main.ts\" import width\npub fn main(a: Slice[u8], b: Slice[u8]) -> u32:\n\treturn width()\n";
    let api = scripts(API).unwrap();
    for entry in [None, Some("main")] {
        let err = app_module(caller, &api, entry).err().unwrap();
        assert!(err.to_string().contains("at most one"), "{err}");
    }
    let eight = pair.replace("a: Slice[u8], b:", "a, b, c, d, e, f, g, h:");
    let (_, many) = kernel_module(&eight).unwrap();
    let host = generate::rust(&many, &[], &[], &[]);
    assert_eq!(host.matches("=byte_view(vm,args[").count(), 8);
    assert!(kernel_module(&eight.replace("g, h:", "g, h, i:")).is_err());
    assert!(kernel_module(&pair.replace("b: Slice", "edit b: Slice")).is_err());
}

// @ref LLP 0041.005#closed-calls — selecting an entry or importing a script
// must never re-enable implicit Beam providers.
#[test]
fn k_roots_reject_an_implicit_provider() {
    let bad = "pub fn f(x: u32) -> u32:\n  return absent(x)\n";
    let api = scripts(API).unwrap();
    for err in [
        signatures::standalone(bad, "f").err(),
        kernel_module(bad).err(),
        app_module(&APP.replace("width()", "absent()"), &api, Some("observe")).err(),
    ] {
        let text = err.unwrap().to_string();
        assert!(text.contains("LSR0102") && text.contains("absent"), "{text}");
    }
}

//! @ref LLP 0049.010.005#revision — a second entry owns the only
//! writable slot. The existing public definition is never rewritten.
use super::*;
use laser_verify::BoundModule;

pub fn append_value_results(
    verified: &BoundModule<'_>,
    opts: EmitOptions,
    list: &str,
    bundle: &mut EmittedBundle,
) -> Result<(), String> {
    let m = verified.module();
    for (module, name) in list.split(',').filter_map(|s| s.split_once('.')) {
        if module != m.name {
            continue;
        }
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name && f.export_abi && f.is_pub)
            .ok_or_else(|| format!("--value-result needs a public function {module}.{name}"))?;
        if !matches!(f.ret_ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64))
            || f.facets.raw
            || f.facets.fail_sum.is_some()
            || f.facets.must_tail
            || f.operation.is_some()
            || !f.validated.is_empty()
            || verified.variants().iter().any(|v| v.function() == name)
            || !opts.static_internal
            || opts.header_inline
            || !is_valid_symbol_prefix(&opts.symbol_prefix)
        {
            return Err(format!(
                "--value-result {name} requires ordinary K returning u32 or u64"
            ));
        }
        let mut c_types = vec![];
        let mut c_args = vec![];
        let mut raw = vec![];
        let mut safe = vec![];
        let mut args = vec![];
        for (i, p) in f.params.iter().enumerate() {
            let param = &f.locals[p.0 as usize];
            let err = format!("--value-result {name} requires read-only unsigned inputs");
            if param.mode != laser_syntax::ParamMode::In || param.is_project {
                return Err(err);
            }
            let arg = format!("arg{i}");
            c_types.push(format!("{} {arg}", c_ty(param.ty, m)));
            c_args.push(arg.clone());
            let (s, slice) = match param.ty {
                Ty::Scalar(s) => (s, false),
                Ty::Slice {
                    elem,
                    writable: false,
                } => (elem, true),
                _ => return Err(err),
            };
            if !matches!(s, ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64) {
                return Err(err);
            }
            let ty = scalar_tag(s);
            if slice {
                safe.push(format!("{arg}: &[{ty}]"));
                raw.push(format!("{arg}: LaserSlice<{ty}>"));
                args.push(format!("LaserSlice {{ ptr: {arg}.as_ptr(), len: u32::try_from({arg}.len()).map_err(|_| LaserError::OverflowTrap)? }}"));
            } else {
                safe.push(format!("{arg}: {ty}"));
                raw.push(format!("{arg}: {ty}"));
                args.push(arg);
            }
        }
        let prefix = &opts.symbol_prefix;
        let entry = format!("value_{name}");
        let helper = format!("k_local_result_{name}");
        let result = format!("{prefix}k_pair_{name}");
        for new in [&entry, &helper, &format!("k_pair_{name}")] {
            if m.functions.iter().any(|f| &f.name == new)
                || m.imported_fns.iter().any(|f| &f.name == new)
            {
                return Err(format!("--value-result name collision {new}"));
            }
        }
        // Render only this body. Ordinary and selected callees already
        // exist in the parent translation unit, with the same prefix.
        let mut copy = CEmitter::new(m, opts.clone());
        copy.private_host = true;
        copy.fresh_result = true;
        copy.check_reverse_exports = true;
        let mut implementation = f.clone();
        implementation.name = helper.clone();
        copy.emit_fn_def(&implementation);
        copy.check_bindings()?;
        bundle.c_source.push_str(&copy.c);
        let ty = c_ty(f.ret_ty, m);
        let fields = format!("typedef struct {{ uint64_t status, value; }} {result};");
        let parameters = if c_types.is_empty() {
            "void".into()
        } else {
            c_types.join(", ")
        };
        let signature = format!("{result} {prefix}{entry}({parameters})");
        c_args.push("&value".into());
        writeln!(
            bundle.c_source,
            "{fields}
{signature} {{
    {ty} value = 0;
    uint32_t status = {prefix}{helper}({});
    return ({result}){{status, status == LASER_OK ? (uint64_t)value : 0}};
}}",
            c_args.join(", ")
        )
        .unwrap();
        let end = bundle
            .c_header
            .rfind("#endif")
            .ok_or("missing C header guard")?;
        bundle
            .c_header
            .insert_str(end, &format!("{fields}\n{signature};\n"));
        // A private Rust module per operation also keeps the raw
        // result type and declaration out of the user's namespace.
        let ret = if ty == "uint32_t" { "u32" } else { "u64" };
        writeln!(
            bundle.rust_ffi,
            "
#[allow(dead_code)]
mod {helper} {{
    use super::ffi::*;
    #[repr(C)]
    struct Pair {{ status: u64, value: u64 }}
    unsafe extern \"C\" {{
        #[link_name = \"{prefix}{entry}\"]
        fn invoke({}) -> Pair;
    }}
    pub fn {entry}({}) -> Result<{ret}, LaserError> {{
        let pair = unsafe {{ invoke({}) }};
        LaserError::from_status(pair.status as u32)?;
        Ok(pair.value as {ret})
    }}
}}
#[allow(unused_imports)]
pub use {helper}::{entry};",
            raw.join(", "),
            safe.join(", "),
            args.join(", ")
        )
        .unwrap();
    }
    Ok(())
}

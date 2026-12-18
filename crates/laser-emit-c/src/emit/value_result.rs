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
    append(verified, opts, list, bundle, false, None).map(|_| ())
}

// @ref LLP 0049.011.000#final-experiment — route only in the secondary
// definitions. The declarations can appear in either dependency order.
pub struct ValuePlan<'a> {
    modules: Vec<&'a IrModule>,
    list: &'a str,
    prefix: &'a str,
    schedule: Option<LoopSchedule>,
}

impl ValuePlan<'_> {
    pub fn schedule(&self) -> Option<&LoopSchedule> {
        self.schedule.as_ref()
    }

    pub fn unroll(&mut self, request: &str, provider: &str) -> Result<(), String> {
        let bad = "--unroll-loop expects module.function=width[+accumulator] in --value-result";
        let (root, spec) = request.split_once('=').ok_or(bad)?;
        let (module, function) = root.split_once('.').ok_or(bad)?;
        if !self.list.split(',').any(|n| n == root) || self.schedule.is_some() {
            return Err(bad.into());
        }
        let m = self.modules.iter().find(|m| m.name == module).ok_or(bad)?;
        self.schedule = Some(LoopSchedule::resolve(m, function, spec, provider)?);
        Ok(())
    }

    pub fn append(
        &self,
        verified: &BoundModule<'_>,
        opts: EmitOptions,
        bundle: &mut EmittedBundle,
    ) -> Result<Vec<ValueSite>, String> {
        if self.prefix != opts.symbol_prefix
            || !self
                .modules
                .iter()
                .any(|&m| std::ptr::eq(m, verified.module()))
        {
            return Err("--value-calls module or prefix outside the checked plan".into());
        }
        append(verified, opts, self.list, bundle, true, self.schedule())
    }
}

fn append(
    verified: &BoundModule<'_>,
    opts: EmitOptions,
    list: &str,
    bundle: &mut EmittedBundle,
    route: bool,
    schedule: Option<&LoopSchedule>,
) -> Result<Vec<ValueSite>, String> {
    let m = verified.module();
    let mut edges = vec![];
    let targets = if route {
        if opts.force_all_checks || !m.closed_calls {
            return Err("--value-calls requires checked K without --force-all-checks".into());
        }
        Some(prototypes(
            m,
            &opts.symbol_prefix,
            list,
            &mut bundle.c_source,
        )?)
    } else {
        None
    };
    for (module, name) in list.split(',').filter_map(|s| s.split_once('.')) {
        if module != m.name {
            continue;
        }
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name && f.export_abi && f.is_pub)
            .ok_or_else(|| format!("--value-result needs a public function {module}.{name}"))?;
        if !eligible(verified, f)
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
            if !input(param) {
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
        copy.value_calls = targets.as_ref().map(|names| Calls {
            names: names.clone(),
            addresses: BTreeSet::new(),
            edges: vec![],
        });
        copy.private_host = true;
        copy.fresh_result = true;
        copy.schedule = schedule
            .filter(|p| p.root == format!("{module}.{name}"))
            .cloned();
        copy.check_reverse_exports = true;
        let mut implementation = f.clone();
        implementation.name = helper.clone();
        copy.emit_fn_def(&implementation);
        if copy.schedule.is_some() {
            return Err("--unroll-loop did not reach selected loop".into());
        }
        copy.check_bindings()?;
        if let Some(calls) = copy.value_calls {
            if calls
                .edges
                .iter()
                .any(|site| calls.addresses.contains(&site.temporary))
            {
                return Err(format!(
                    "--value-calls result also passed by address in {module}.{name}"
                ));
            }
            for (edge, count) in copy.inline_sites {
                if bundle.inline_sites.insert(edge, count).is_some() {
                    return Err("duplicate inline request across calling conventions".into());
                }
            }
            edges.extend(calls.edges);
        }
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
            "{declaration}
{signature} {{
    {ty} value = 0;
    uint32_t status = {prefix}{helper}({});
    return ({result}){{status, status == LASER_OK ? (uint64_t)value : 0}};
}}",
            c_args.join(", "),
            declaration = if route { "" } else { &fields }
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
    Ok(edges)
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub struct ValueSite {
    pub edge: [String; 2],
    pub caller_id: u32,
    pub temporary: u32,
}

fn eligible(unit: &BoundModule<'_>, f: &IrFunction) -> bool {
    f.is_pub
        && f.export_abi
        && matches!(f.ret_ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64))
        && !f.facets.raw
        && f.facets.fail_sum.is_none()
        && !f.facets.must_tail
        && f.operation.is_none()
        && f.validated.is_empty()
        && !unit.variants().iter().any(|v| v.function() == f.name)
}

fn input(p: &LocalDecl) -> bool {
    p.mode == laser_syntax::ParamMode::In
        && !p.is_project
        && matches!(
            p.ty,
            Ty::Scalar(ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64)
                | Ty::Slice {
                    elem: ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64,
                    writable: false
                }
        )
}

// @ref LLP 0049.011.000#revision — an imported K call has a local name
// in the IR. Check its unique qualified provider and all aliases before
// writing *any* prototypes. Static names in unrelated modules may repeat.
pub fn validate_value_graph<'a>(
    modules: &'a [BoundModule<'_>],
    list: &'a str,
    prefix: &'a str,
) -> Result<ValuePlan<'a>, String> {
    if !is_valid_symbol_prefix(prefix)
        || modules
            .iter()
            .map(|u| &u.module().name)
            .collect::<BTreeSet<_>>()
            .len()
            != modules.len()
    {
        return Err("invalid value prefix or duplicate module".into());
    }
    let mut exports = BTreeSet::new();
    let mut generated = BTreeSet::new();
    let mut selected = BTreeSet::new();
    for item in list.split(',') {
        let (owner, name) = item.split_once('.').ok_or("invalid --value-result")?;
        let unit = modules
            .iter()
            .find(|u| u.module().name == owner)
            .ok_or_else(|| format!("unknown --value-result {item}"))?;
        let Some(f) = unit
            .module()
            .functions
            .iter()
            .find(|f| f.name == name && f.is_pub && f.export_abi)
        else {
            return Err(format!("--value-result needs a public function {item}"));
        };
        if !eligible(unit, f) {
            return Err(format!(
                "--value-result {name} requires ordinary K returning u32 or u64"
            ));
        }
        if f.params.iter().any(|p| !input(&f.locals[p.0 as usize])) {
            return Err(format!(
                "--value-result {name} requires read-only unsigned inputs"
            ));
        }
        for stem in ["k_pair_", "value_", "k_local_result_"] {
            if !generated.insert(format!("{stem}{name}")) {
                return Err(format!("--value-result name collision {item}"));
            }
        }
        selected.insert((owner, name));
    }
    for unit in modules {
        let m = unit.module();
        for f in &m.functions {
            if f.export_abi && !exports.insert(f.name.as_str()) {
                return Err(format!("duplicate public symbol {}", f.name));
            }
            if generated.contains(&f.name) {
                return Err(format!("--value-result name collision {}", f.name));
            }
        }
        // These C typedefs use the source name directly, without the
        // link prefix. A collision can span two distinct client headers.
        for ty in m
            .records
            .iter()
            .map(|r| &r.name)
            .chain(m.sums.iter().map(|s| &s.name))
        {
            if ty
                .strip_prefix(prefix)
                .is_some_and(|name| generated.contains(name))
            {
                return Err(format!("--value-result type name collision {ty}"));
            }
        }
        let mut imports = BTreeSet::new();
        for imp in &m.imported_fns {
            if !imports.insert(&imp.name) {
                return Err(format!("ambiguous value import {}", imp.name));
            }
            if selected.contains(&(imp.module.as_str(), imp.name.as_str()))
                && !modules
                    .iter()
                    .any(|u| u.module().imported_target(imp).is_some())
            {
                return Err(format!("invalid value binding {}.{}", imp.module, imp.name));
            }
        }
    }
    Ok(ValuePlan {
        modules: modules.iter().map(|u| u.module()).collect(),
        list,
        prefix,
        schedule: None,
    })
}

pub(super) struct Calls {
    addresses: BTreeSet<u32>,
    names: BTreeSet<String>,
    edges: Vec<ValueSite>,
}

// Only native bindings in a single-prefix checked graph. Types and
// providers are checked separately by the graph and by pair emission.
fn prototypes(
    m: &IrModule,
    prefix: &str,
    list: &str,
    source: &mut String,
) -> Result<BTreeSet<String>, String> {
    let names: BTreeSet<_> = list.split(',').map(str::to_owned).collect();
    let mut declared = BTreeSet::new();
    let mut declare = |owner: &str, name: &str, params: Vec<Ty>| -> Result<(), String> {
        if !names.contains(&format!("{owner}.{name}")) {
            return Ok(());
        }
        if !declared.insert(name.to_owned()) {
            return Err(format!("ambiguous value target {name}"));
        }
        let formals = params.into_iter().map(|ty| c_ty(ty, m)).collect::<Vec<_>>();
        let args = if formals.is_empty() {
            "void".to_string()
        } else {
            formals.join(", ")
        };
        let pair = format!("{prefix}k_pair_{name}");
        writeln!(source, "typedef struct {{ uint64_t status, value; }} {pair};\n{pair} {prefix}value_{name}({args});").unwrap();
        Ok(())
    };
    for f in m.functions.iter().filter(|f| f.is_pub && f.export_abi) {
        declare(
            &m.name,
            &f.name,
            f.params.iter().map(|p| f.locals[p.0 as usize].ty).collect(),
        )?;
    }
    for f in &m.imported_fns {
        declare(&f.module, &f.name, f.params.iter().map(|p| p.2).collect())?;
    }
    Ok(names)
}

impl CEmitter<'_> {
    pub(crate) fn note_call_address(&mut self, id: LocalId) {
        if let Some(calls) = &mut self.value_calls {
            calls.addresses.insert(id.0);
        }
    }

    // A scalar result goes to an ANF temporary even for a source assignment.
    // Keep all error handling in the existing call emitter.
    pub(crate) fn value_call(
        &mut self,
        f: &IrFunction,
        dst: Option<LocalId>,
        callee: (&str, &str, Ty),
        args: &[String],
        pad: &str,
    ) -> Option<u32> {
        let (owner, name, ty) = callee;
        let calls = self.value_calls.as_ref()?;
        let qualified = format!("{owner}.{name}");
        if !calls.names.contains(&qualified) {
            return None;
        }
        if owner != self.module.name {
            let mut imports = self
                .module
                .imported_fns
                .iter()
                .filter(|imp| imp.name == name);
            if !imports
                .next()
                .is_some_and(|imp| imp.module == owner && imp.ret_ty == ty)
                || imports.next().is_some()
                || self.bindings.is_some()
            {
                self.unbound = Some(format!("invalid native binding for {qualified}"));
                return None;
            }
        }
        let Some(id) = dst.filter(|id| {
            f.locals.get(id.0 as usize).is_some_and(|l| {
                l.id == *id
                    && l.is_temp
                    && l.mode == laser_syntax::ParamMode::In
                    && !l.is_param
                    && !l.is_project
                    && !l.is_mut
                    && !l.field_snapshot
                    && l.ty == ty
                    && matches!(ty, Ty::Scalar(ScalarTy::U32 | ScalarTy::U64))
            })
        }) else {
            self.unbound = Some(format!(
                "--value-calls needs a fresh scalar temporary for {qualified}"
            ));
            return None;
        };
        let caller = &self.module.func(f.id).name;
        let edge = [format!("{}.{caller}", self.module.name), qualified];
        let directed = self.opts.value_inline_edges.contains(&edge);
        if directed {
            *self.inline_sites.entry(edge.clone()).or_default() += 1;
        }
        self.value_calls.as_mut()?.edges.push(ValueSite {
            edge,
            caller_id: f.id.0,
            temporary: id.0,
        });
        let st = self.next_tmp();
        let prefix = &self.opts.symbol_prefix;
        // @ref LLP 0049.016.007#revision — mark the routed assignment
        // alone. Leave argument guards and success-only writeback intact.
        if directed {
            writeln!(self.c, "{pad}{prefix}k_pair_{name} _pair_{st};").unwrap();
            write!(self.c, "{pad}[[clang::always_inline]] ").unwrap();
        } else {
            write!(self.c, "{pad}{prefix}k_pair_{name} ").unwrap();
        }
        writeln!(
            self.c,
            "_pair_{st} = {prefix}value_{name}({});\n\
             {pad}uint32_t _st_{st} = (uint32_t)_pair_{st}.status;\n\
             {pad}if (_st_{st} == LASER_OK) l_{} = ({})_pair_{st}.value;",
            args.join(", "),
            id.0,
            c_ty(ty, self.module)
        )
        .unwrap();
        Some(st)
    }
}

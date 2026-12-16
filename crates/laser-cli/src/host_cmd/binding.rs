//! @ref LLP 0043.034.000#operational-rules — one signature set for
//! the checker, Rust adapter, Wasm operations and their metadata.
use crate::Target;
use laser_emit_c::{emit::emit_host_body, is_valid_symbol_prefix};
use laser_ir::*;
use laser_syntax::ParamMode;
mod native;
mod web;

pub(super) struct HostUnit {
    module: IrModule,
    prefix: String,
    wasm: bool,
    imports: Vec<Sig>,
    entries: Vec<Sig>,
}

pub(super) struct HostCode {
    pub(super) c: String,
    pub(super) rust: String,
}

#[derive(Copy, Clone)]
struct Wire {
    tag: &'static str,
    c: &'static str,
    view: Option<&'static str>,
}

impl Wire {
    // @ref LLP 0043.037.000#revision — check both input directions
    // here, before the check/build split. Results remain scalar.
    fn input(ty: Ty, wasm: bool) -> Result<Self, String> {
        let Ty::Slice {
            elem,
            writable: false,
        } = ty
        else {
            return Self::scalar(ty, false);
        };
        if wasm {
            return Err("borrowed host inputs require a native target".into());
        }
        let (tag, c, elem) = match elem {
            ScalarTy::U8 => ("Slice[u8]", "LaserSliceU8", "u8"),
            ScalarTy::U32 => ("Slice[u32]", "LaserSliceU32", "u32"),
            _ => return Err("expected Slice[u8] or Slice[u32] host input".into()),
        };
        Ok(Self {
            tag,
            c,
            view: Some(elem),
        })
    }

    fn scalar(ty: Ty, small: bool) -> Result<Self, String> {
        let (tag, c) = match ty {
            Ty::Scalar(ScalarTy::Bool) => ("bool", "bool"),
            Ty::Scalar(ScalarTy::U8) => ("u8", "uint8_t"),
            Ty::Scalar(ScalarTy::I32) => ("i32", "int32_t"),
            Ty::Scalar(ScalarTy::U32) => ("u32", "uint32_t"),
            Ty::Scalar(ScalarTy::I64) if !small => ("i64", "int64_t"),
            Ty::Scalar(ScalarTy::U64) if !small => ("u64", "uint64_t"),
            Ty::Scalar(ScalarTy::I64 | ScalarTy::U64) => {
                return Err("wasm32 host results must fit 32 bits".into());
            }
            _ => {
                return Err(
                    "host inputs and results must be fixed-width integer or bool copies".into(),
                );
            }
        };
        Ok(Self { tag, c, view: None })
    }
}

struct Sig {
    name: String,
    args: Vec<(String, Wire)>,
    result: Wire,
}
fn identifier(n: &str) -> bool {
    is_valid_symbol_prefix(n)
        && !n.starts_with("__k")
        && !matches!(n, "_" | "crate" | "self" | "super" | "Self")
}
impl Sig {
    fn new<'a>(
        name: &str,
        params: impl Iterator<Item = (&'a str, ParamMode, Ty)>,
        result: Ty,
        wasm: bool,
    ) -> Result<Self, String> {
        if !identifier(name) {
            return Err(format!("unsupported host binding name {name}"));
        }
        let mut args = vec![];
        for (label, mode, ty) in params {
            if !is_valid_symbol_prefix(label) || mode != ParamMode::In {
                return Err(format!("host entry {name} requires named read-only inputs"));
            }
            args.push((label.to_owned(), Wire::input(ty, wasm)?))
        }
        Ok(Self {
            name: name.into(),
            args,
            result: Wire::scalar(result, wasm)?,
        })
    }

    fn schema(&self, wasm: bool) -> String {
        let args = self
            .args
            .iter()
            .map(|(n, t)| format!(r#"{{"name":"{n}","type":"{}"}}"#, t.tag))
            .collect::<Vec<_>>()
            .join(",");
        let encoding = if wasm {
            format!(r#","reply":"{}""#, web::reply(self.result))
        } else {
            String::new()
        };
        format!(
            r#"{{"name":"{}","args":[{args}],"result":"{}"{encoding}}}"#,
            self.name, self.result.tag
        )
    }

    fn parameters(&self, mut emit: impl FnMut(usize, Wire) -> String) -> String {
        self.args
            .iter()
            .enumerate()
            .map(|(i, (_, t))| emit(i, *t))
            .collect::<Vec<_>>()
            .join(", ")
    }
    fn values(&self) -> String {
        self.parameters(|i, _| format!("a{i}"))
    }
    fn c_decl(&self) -> String {
        self.parameters(|i, t| format!("{} a{i}", t.c))
    }
}

fn after(list: &str) -> String {
    if list.is_empty() {
        String::new()
    } else {
        format!(", {list}")
    }
}

impl HostUnit {
    pub(super) fn new(
        path: &std::path::Path,
        name: &str,
        source: &str,
        target: Target,
    ) -> Result<Self, String> {
        let checked = super::check::resolve(path, name, source, target)?;
        let module = &checked.module;
        let wasm = target == Target::Wasm32;
        if !module.closed_calls || !module.externs.is_empty() || !module.imported_roms.is_empty() {
            return Err("expected a standalone K host unit".into());
        }
        let mut imports = vec![];
        for f in &module.imported_fns {
            if f.module != "$host" {
                return Err("host calls require a standalone unit".into());
            }
            imports.push(
                Sig::new(
                    &f.name,
                    f.params.iter().map(|(n, m, t, _)| (n.as_str(), *m, *t)),
                    f.ret_ty,
                    wasm,
                )
                .map_err(|e| checked.at_operation(&f.name, e))?,
            );
        }
        let mut entries = vec![];
        for f in module.functions.iter().filter(|f| f.export_abi) {
            let params = f.params.iter().map(|id| {
                let l = &f.locals[id.0 as usize];
                (l.name.as_str(), l.mode, l.ty)
            });
            entries.push(Sig::new(&f.name, params, f.ret_ty, wasm)?);
        }
        if entries.is_empty() {
            return Err("a host unit needs a public entry".into());
        }
        let mut unit = Self {
            module: checked.module,
            prefix: String::new(),
            wasm,
            imports,
            entries,
        };
        // @ref LLP 0043.034.001#binding — the checked body, table order,
        // label names and wire conventions all determine the paired symbols.
        let ir = laser_sunfish::SunfishCache::compute_normalized_ir_hash(&unit.module, &[]);
        let abi = match target {
            Target::Wasm32 => "wasm32".into(),
            Target::Native(width) => format!("native{}", width.bits()),
            Target::Portable => format!("native{}", usize::BITS),
        };
        let version = unit.version();
        let material = format!(
            "host-v{version}\n{}\n{abi}\n{ir}\n{}",
            laser_sunfish::COMPILER_SRC_FINGERPRINT,
            unit.schema()
        );
        let key = laser_sunfish::blake3_hex(material.as_bytes());
        unit.prefix = format!("laserk_host_v{version}_{key}_");
        Ok(unit)
    }
    fn version(&self) -> u8 {
        let mut signatures = self.imports.iter().chain(&self.entries);
        if signatures.any(|s| s.args.iter().any(|(_, t)| t.view.is_some())) {
            2
        } else {
            1
        }
    }

    pub(super) fn schema(&self) -> String {
        let list = |s: &[Sig]| {
            s.iter()
                .map(|f| f.schema(self.wasm))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            r#"{{"version":{},"module":"{}","prefix":"{}","imports":[{}],"entries":[{}]}}"#,
            self.version(),
            self.module.name,
            self.prefix,
            list(&self.imports),
            list(&self.entries)
        )
    }
    pub(super) fn exports(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|s| format!("{}{}", self.prefix, s.name))
            .collect()
    }
    pub(super) fn emit(&self) -> Result<HostCode, String> {
        let mut code = HostCode {
            c: emit_host_body(&self.module)?,
            rust: String::new(),
        };
        if self.wasm {
            web::emit(self, &mut code.c)
        } else {
            native::emit(self, &mut code)
        }
        Ok(code)
    }
}

//! @ref LLP 0049.012.005#revision — one request drives both the
//! typed caller obligation and the borrowed native adapter.
use super::*;
use laser_ir::{ScalarTy, Ty};
use std::collections::BTreeSet;
use std::fmt::Write;

pub(super) struct View<'a> {
    pub root: &'a str,
    pub module: &'a str,
    pub function: &'a str,
    pub width: usize,
    pub name: String,
}

pub(super) fn parse<'a>(
    list: Option<&'a str>,
    callers: Option<&str>,
    values: Option<&str>,
) -> Result<Vec<View<'a>>, String> {
    let mut seen = BTreeSet::new();
    let mut views = Vec::new();
    for item in list.into_iter().flat_map(|s| s.split(',')) {
        let invalid = || format!("--fixed-view expects module.function=N, 1..16, got {item:?}");
        let (root, n) = item.split_once('=').ok_or_else(invalid)?;
        let (module, function) = root.split_once('.').ok_or_else(invalid)?;
        let width: usize = n.parse().map_err(|_| invalid())?;
        if !is_valid_symbol_prefix(module)
            || !is_valid_symbol_prefix(function)
            || !(1..=16).contains(&width)
            || n != width.to_string()
        {
            return Err(invalid());
        }
        for (name, args) in [("--emit-caller", callers), ("--value-result", values)] {
            if !args.is_some_and(|a| a.split(',').any(|s| s == root)) {
                return Err(format!("--fixed-view needs {root} in {name}"));
            }
        }
        let name = format!("fixed_{width}_{function}");
        if !seen.insert(name.clone()) {
            return Err(format!("--fixed-view repeated symbol {name}"));
        }
        views.push(View {
            root,
            module,
            function,
            width,
            name,
        });
    }
    Ok(views)
}

impl View<'_> {
    pub fn theorem(&self) -> String {
        format!(
            "Fixed.M_{}.F_{}.N{}",
            self.module, self.function, self.width
        )
    }

    pub fn check(&self, modules: &[BoundModule<'_>]) -> Result<(), String> {
        let root = self.root;
        let mut found = false;
        for unit in modules {
            let m = unit.module();
            if m.functions
                .iter()
                .any(|f| f.name == self.name && (m.name == self.module || f.export_abi))
                || m.name == self.module && m.imported_fns.iter().any(|f| f.name == self.name)
            {
                return Err(format!("--fixed-view symbol collision {}", self.name));
            }
            if m.name != self.module {
                continue;
            }
            let f = m
                .functions
                .iter()
                .find(|f| f.name == self.function && f.export_abi && f.is_pub)
                .ok_or_else(|| format!("--fixed-view unknown public caller {root}"))?;
            if f.ret_ty != Ty::Scalar(ScalarTy::U64)
                || f.params.len() != 1
                || f.locals[f.params[0].0 as usize].ty
                    != (Ty::Slice {
                        elem: ScalarTy::U64,
                        writable: false,
                    })
            {
                return Err(format!(
                    "--fixed-view {root} needs one read-only Slice[u64] and a u64 result"
                ));
            }
            found = true;
        }
        if !found {
            return Err(format!("--fixed-view unknown caller {root}"));
        }
        Ok(())
    }

    // No unchecked return on a trap. This is ordinary specialization
    // at a constant length. Only native optimization may elide checks.
    pub fn append(&self, prefix: &str, b: &mut laser_emit_c::EmittedBundle) -> Result<(), String> {
        let name = &self.name;
        let n = self.width;
        let function = self.function;
        let sig = format!("uint64_t {prefix}{name}(const uint64_t (*words)[{n}])");
        let end = b
            .c_header
            .rfind("#endif")
            .ok_or("missing fixed view header guard")?;
        b.c_header.insert_str(
            end,
            &format!(
                "/* Borrow one non-null, aligned, initialized array, alive and immutable for this call. */\n{sig};\n"
            ),
        );
        writeln!(
            b.c_source,
            r#"
{sig} {{
    uint64_t value = 0;
    uint32_t status = {prefix}k_local_result_{function}((LaserSliceU64){{ *words, {n}u }}, &value);
    if (status != LASER_OK) __builtin_trap();
    return value;
}}"#
        )
        .unwrap();
        writeln!(
            b.rust_ffi,
            r#"
#[inline]
pub fn {name}(words: &[u64; {n}]) -> u64 {{
    unsafe extern "C" {{
        #[link_name = "{prefix}{name}"]
        fn invoke(words: *const [u64; {n}]) -> u64;
    }}
    // The shared array stays initialized and borrowed throughout this read-only call.
    unsafe {{ invoke(words) }}
}}"#
        )
        .unwrap();
        Ok(())
    }
}

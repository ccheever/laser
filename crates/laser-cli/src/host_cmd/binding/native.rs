//! @ref LLP 0043.034.001#cost-of-constructing-a-table — specialize
//! the methods by type. Only the borrowed frame changes at runtime.
use super::{HostCode, HostUnit, Sig, Wire, after};
use std::fmt::Write as _;

fn raw(t: Wire) -> String {
    match t.view {
        Some(elem) => format!("View<{elem}>"),
        None => t.tag.into(),
    }
}

impl Sig {
    fn rust_parameters(&self, public: bool) -> String {
        after(&self.parameters(|i, t| {
            let ty = match t.view {
                Some(elem) if public => format!("&[{elem}]"),
                _ => raw(t),
            };
            format!("a{i}: {ty}")
        }))
    }

    // @ref LLP 0043.037.001#revision — validate all arguments before
    // dispatch. The borrowed descriptor stays on this stack frame.
    fn views(&self, entry: bool) -> String {
        let mut checks = String::new();
        for (i, (_, t)) in self.args.iter().enumerate() {
            if t.view.is_none() {
                continue;
            }
            if entry {
                writeln!(checks, "    let Option::Some(a{i}) = View::new(a{i}) else {{ return Result::Err(Error::Trap(2)) }};").unwrap();
            } else {
                writeln!(
                    checks,
                    "    let Option::Some(a{i}) = (unsafe {{ a{i}.borrow() }}) else {{ return 2 }};"
                )
                .unwrap();
            }
        }
        checks
    }
}

pub(super) fn emit(unit: &HostUnit, code: &mut HostCode) {
    let c = &mut code.c;
    let r = &mut code.rust;
    r.push_str("#[allow(dead_code, non_snake_case, clippy::too_many_arguments)]\npub mod host {\n");
    r.push_str(include_str!("frame.rs.in"));
    if unit.version() == 2 {
        r.push_str(include_str!("view.rs.in"));
    }
    r.push_str("pub trait Host {\n    type Error;\n");
    let mut table = String::from(
        "#[repr(C)]\nstruct Table {\n    data: *const c_void,\n    ops: *const Methods,\n}\n#[repr(C)]\nstruct Methods {\n",
    );
    let mut init = String::new();
    let mut hooks = String::new();
    c.push_str("\ntypedef struct {\n");
    for (i, s) in unit.imports.iter().enumerate() {
        let name = format!("r#{}", s.name);
        let ty = s.result.tag;
        let decl = s.rust_parameters(true);
        let raw_decl = s.rust_parameters(false);
        let views = s.views(false);
        let args = after(&s.values());
        let ct = s.result.c;
        writeln!(
            r,
            "    fn {name}(&mut self{decl}) -> Result<{ty},Self::Error>;"
        )
        .unwrap();
        writeln!(
            table,
            "    f{i}: unsafe extern \"C\" fn(*const c_void{}, *mut {ty})->u32,",
            after(&s.parameters(|_, t| raw(t)))
        )
        .unwrap();
        write!(init, " f{i}: __k_hook{i}::<H>,").unwrap();
        writeln!(hooks,r#"unsafe extern "C" fn __k_hook{i}<H:Host>(data:*const c_void{raw_decl}, out:*mut {ty}) -> u32 {{
{views}    unsafe {{ Frame::invoke(data,out,|h| <H as Host>::{name}(h{args})) }}
}}"#).unwrap();
        writeln!(
            c,
            "    uint32_t (*f{i})(const void *{}, {ct} *);",
            after(&s.parameters(|_, t| t.c.into()))
        )
        .unwrap();
    }
    c.push_str("} LaserkHostMethods;\ntypedef struct {\n    const void *data;\n    const LaserkHostMethods *ops;\n} LaserkHostTable;\n");
    r.push_str("}\n");
    r.push_str(&table);
    r.push_str("}\n");
    r.push_str(&hooks);
    for (i, s) in unit.imports.iter().enumerate() {
        writeln!(
            c,
            "static uint32_t laserk_hook_{}(void *ctx{}, {} *out) {{
    const LaserkHostTable *h = ctx;
    return h->ops->f{i}(h->data{}, out);
}}",
            s.name,
            after(&s.c_decl()),
            s.result.c,
            after(&s.values())
        )
        .unwrap();
    }
    for s in &unit.entries {
        let symbol = format!("{}{}", unit.prefix, s.name);
        let args = after(&s.values());
        writeln!(
            c,
            "uint32_t {symbol}(void *ctx{}, {} *out) {{
    return laserk_body_{}(ctx{args}, out);
}}",
            after(&s.c_decl()),
            s.result.c,
            s.name
        )
        .unwrap();
        let name = format!("r#{}", s.name);
        let ty = s.result.tag;
        let decl = s.rust_parameters(true);
        let raw_decl = s.rust_parameters(false);
        let views = s.views(true);
        writeln!(
            r,
            r#"pub fn {name}<H:Host>(implementation:&mut H{decl}) -> Result<{ty},Error<H::Error>> {{
    unsafe extern "C" {{
        #[link_name="{symbol}"]
        fn __k_enter(table:*const Table{raw_decl},out:*mut {ty})->u32;
    }}
{views}    let frame=Frame::new(implementation);
    let table=Table{{
        data: (&frame as *const Frame<'_,H>).cast(),
        ops: &Methods{{{init} }},
    }};
    let mut result={ty}::default();
    // SAFETY: this paired entry accepts exactly this table and does not
    // retain pointers. Both values stay in place for the entire call.
    let status=unsafe {{ __k_enter(&table{args},&mut result) }};
    frame.finish(status,result)
}}"#
        )
        .unwrap();
    }
    r.push_str("}\n");
}

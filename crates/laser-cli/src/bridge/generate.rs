//! Script thunks and public Rust session methods share a single signature table.
use super::{
    records::{FLAG, Shape, Wire, shapes},
    signatures::Sig,
};
use std::collections::BTreeSet;
use std::fmt::Write;

pub(super) fn typescript(exports: &[Sig], module: &str, tag: &str) -> String {
    let mut ts = format!("// Generated from {module}.lsrk. All numbers must fit u32.\n");
    let mut seen = BTreeSet::new();
    for shape in shapes(exports) {
        if seen.insert(&shape.name) {
            writeln!(ts, "export type {} = {{", shape.name).unwrap();
            for (name, ty) in &shape.fields {
                writeln!(
                    ts,
                    "  {name}: {};",
                    if *ty == FLAG { "boolean" } else { "number" }
                )
                .unwrap();
            }
            ts.push_str("};\n");
        }
    }
    for Sig { name, params, ret } in exports {
        let args = params
            .iter()
            .map(|(n, t)| format!("{n}: {}", t.typescript()))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(ts,"export const {name} = (globalThis as unknown as {{ __k_{tag}{name}({args}): {} }}).__k_{tag}{name};",ret.typescript()).unwrap();
    }
    ts
}

// The C emitter already checks size. Independently check both compilers'
// chosen field offsets and alignment against the negotiated wire layout.
pub(super) fn check_layouts<'a>(c: &mut String, api: impl Iterator<Item = &'a Shape>) {
    let mut seen = BTreeSet::new();
    for s in api {
        let name = &s.name;
        if !seen.insert(name) {
            continue;
        }
        let layout = s.layout();
        writeln!(c,"\n#include <stddef.h>\n_Static_assert(_Alignof({name}) == {}u, \"bridge alignment for {name}\");",layout.align).unwrap();
        for f in layout.fields {
            writeln!(
                c,
                "_Static_assert(offsetof({name}, {}) == {}u, \"bridge offset for {name}.{}\");",
                f.name, f.offset, f.name
            )
            .unwrap();
        }
    }
}

// Prefer script names for embedded callers. Unrelated K modules can assign
// different layouts to the same local name, even in the same executable.
#[derive(Default)]
struct Bindings(Vec<(Shape, String)>);

impl Bindings {
    fn register(&mut self, api: &[Sig]) {
        for shape in shapes(api) {
            if self.0.iter().any(|(s, _)| s == shape) {
                continue;
            }
            let mut name = shape.name.clone();
            while self.0.iter().any(|(_, n)| n == &name) {
                name.push('_')
            }
            self.0.push((shape.clone(), name));
        }
    }
    fn ty(&self, t: &Wire) -> String {
        match t {
            Wire::U32 => "u32".into(),
            Wire::Bool => "bool".into(),
            Wire::Bytes => "Bytes".into(),
            Wire::Record(s) => format!(
                "records::{}",
                self.0.iter().find(|(v, _)| v == s).unwrap().1
            ),
        }
    }
    fn emit(&self, rs: &mut String) {
        rs.push_str("pub mod records {\n");
        for (shape, name) in &self.0 {
            writeln!(
                rs,
                "#[repr(C)] #[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct {name} {{"
            )
            .unwrap();
            for (field, t) in &shape.fields {
                writeln!(
                    rs,
                    "pub r#{field}:{},",
                    if *t == FLAG { "bool" } else { "u32" }
                )
                .unwrap();
            }
            let layout = shape.layout();
            writeln!(rs,"}} const _:()={{ assert!(core::mem::size_of::<{name}>()=={}); assert!(core::mem::align_of::<{name}>()=={});",layout.size,layout.align).unwrap();
            for f in &layout.fields {
                writeln!(
                    rs,
                    "assert!(core::mem::offset_of!({name},r#{})=={});",
                    f.name, f.offset
                )
                .unwrap();
            }
            rs.push_str("};\n");
        }
        rs.push_str("}\n");
        for (s, name) in &self.0 {
            writeln!(rs,"impl Marshal for records::{name} {{ fn read(vm:&Vm,v:Value)->Result<Self,Fault>{{Ok(Self{{").unwrap();
            for (field, _) in &s.fields {
                writeln!(
                    rs,
                    "r#{field}: Marshal::read(vm,own_field(vm,v,{field:?})?)?,"
                )
                .unwrap();
            }
            rs.push_str("})} fn write(&self,vm:&mut Vm)->Result<Value,Fault>{object(vm,&[");
            for (field, t) in &s.fields {
                let val = if *t == FLAG {
                    format!("Value::from_bool(self.r#{field})")
                } else {
                    format!("Value::from_f64(self.r#{field} as f64)")
                };
                writeln!(rs, "({field:?},{val}),").unwrap();
            }
            rs.push_str("])}}\n");
        }
    }
}

pub(super) fn rust(kernel: &[Sig], scripts: &[Sig], imports: &[String], entries: &[Sig]) -> String {
    let mut rs = String::from(include_str!("session.rs.in"));
    let mut bindings = Bindings::default();
    for sigs in [scripts, entries, kernel] {
        bindings.register(sigs);
    }
    bindings.emit(&mut rs);
    rs.push_str("\nfn install(vm:&mut Vm)->Result<(),Fault>{\nlet module=register_external_native(vm,dispatch);\n");
    for (op, s) in kernel.iter().enumerate() {
        let name = &s.name;
        writeln!(
            rs,
            r#"let f=alloc_external_native_fn(vm,"{name}",module,{op}).map_err(|_|Fault::Memory)?;
let root=vm.push_root(Value::from_object(f));
let status=vm.set_global("__k_{name}",vm.root_at(root));
vm.pop_roots(root);
status.map_err(initialization_error)?;"#
        )
        .unwrap();
    }
    rs.push_str("Ok(())}\nfn kernel_call(vm:&mut Vm,args:&[Value],op:u16)->Result<Value,Fault>{\nmatch (op,args.len()) {\n");
    for (op, s) in kernel.iter().enumerate() {
        let name = &s.name;
        writeln!(rs, "({op},{})=>{{", s.params.len()).unwrap();
        let ret = bindings.ty(&s.ret);
        // Marshal every scalar and record before taking a raw byte view.
        for (i, (_, t)) in s.params.iter().enumerate() {
            if *t != Wire::Bytes {
                writeln!(
                    rs,
                    "let a{i}:{}=Marshal::read(vm,args[{i}])?;",
                    bindings.ty(t)
                )
                .unwrap();
            }
        }
        // Each view checks its own bounds. Later checks only read VM state,
        // so even overlapping subviews stay valid until the no_gc call returns.
        for i in s.byte_indices() {
            writeln!(rs, "let a{i}=byte_view(vm,args[{i}])?;").unwrap();
        }
        let (decl, args) = s.abi(&bindings, false);
        writeln!(
            rs,
            r#"unsafe extern "C" {{fn laser_kernel_{name}({decl}out:*mut {ret})->u32;}}
let mut out={ret}::default();
// No VM allocation between borrowing a view and finishing the native call.
let code=unsafe{{laser_kernel_{name}({args}&mut out)}};
native_result(code,out)?.write(vm)
}},"#
        )
        .unwrap();
    }
    rs.push_str("_=>Err(Fault::Type),}}\nconst SCRIPT_NAMES:&[&str]=&[");
    for s in scripts {
        write!(rs, "{:?},", s.name).unwrap()
    }
    rs.push_str("];\n");
    for (slot, s) in scripts.iter().enumerate() {
        let name = &s.name;
        let ret = bindings.ty(&s.ret);
        let call = s.script_call(slot, true);
        writeln!(rs,"impl Session {{pub fn ts_{name}(&mut self,{})->Result<{ret},Fault>{{self.turn({},|turn,_data|{call})}}}}",s.host_args(&bindings),s.loan()).unwrap();
        if imports.contains(name) {
            let (decl, _) = s.abi(&bindings, false);
            let call = s.script_call(slot, false);
            writeln!(
                rs,
                r#"#[unsafe(no_mangle)]
unsafe extern "C" fn laser_app_{name}(ctx:*mut c_void,{decl}out:*mut {ret})->u32{{
    // Only the generated caller supplies this synchronous stack context.
    unsafe{{callback(ctx,out,|turn|{call})}}
}}"#
            )
            .unwrap();
        }
    }
    for s in entries {
        let name = &s.name;
        let ret = bindings.ty(&s.ret);
        let (decl, args) = s.abi(&bindings, true);
        writeln!(
            rs,
            r#"impl Session {{
pub fn k_{name}(&mut self,{})->Result<{ret},Fault>{{
    unsafe extern "C" {{fn laser_app_{name}(ctx:*mut c_void,{decl}out:*mut {ret})->u32;}}
    self.turn({},|turn,_data|{{
        let mut out={ret}::default();
        // Synchronous K keeps neither ctx nor the slice beyond this call.
        let code=unsafe{{laser_app_{name}(std::ptr::from_mut(turn).cast(),{args}&mut out)}};
        native_result(code,out)
    }})
}}}}"#,
            s.host_args(&bindings),
            s.loan()
        )
        .unwrap();
    }
    rs
}

impl Sig {
    fn host_args(&self, b: &Bindings) -> String {
        self.params
            .iter()
            .enumerate()
            .map(|(i, (_, ty))| {
                let rust = if *ty == Wire::Bytes {
                    "Arc<[u8]>".into()
                } else {
                    b.ty(ty)
                };
                format!("a{i}:{rust},")
            })
            .collect()
    }
    fn loan(&self) -> String {
        self.byte_indices().next()
            .map(|i| format!("Some(a{i})"))
            .unwrap_or("None".into())
    }
    fn abi(&self, b: &Bindings, host: bool) -> (String, String) {
        let (mut decl, mut args) = (String::new(), String::new());
        for (i, (_, ty)) in self.params.iter().enumerate() {
            let ptr = indirect(ty);
            let prefix = if ptr { "*const " } else { "" };
            write!(decl, "a{i}:{prefix}{},", b.ty(ty)).unwrap();
            if *ty == Wire::Bytes && host {
                args.push_str("_data.unwrap(),");
            } else if ptr {
                write!(args, "&a{i},").unwrap();
            } else {
                write!(args, "a{i},").unwrap();
            }
        }
        (decl, args)
    }
    fn script_call(&self, slot: usize, host: bool) -> String {
        let mut loan = "None".to_owned();
        let mut args = String::new();
        let mut records = String::new();
        let mut copies = String::new();
        for (i, (_, t)) in self.params.iter().enumerate() {
            match t {
                Wire::U32 => write!(args, "Value::from_f64(a{i} as f64),").unwrap(),
                Wire::Bool => write!(args, "Value::from_bool(a{i}),").unwrap(),
                Wire::Bytes => {
                    args.push_str("Value::UNDEFINED,");
                    let data = if host {
                        "_data.unwrap()".into()
                    } else {
                        format!("a{i}")
                    };
                    loan = format!("Some(({i},{data}))")
                }
                Wire::Record(_) => {
                    if !host && indirect(t) {
                        // Only the compiler's C caller may pass this pointer.
                        // Copy the value on entry, before any VM operation.
                        write!(
                            copies,
                            "if a{i}.is_null(){{return Err(Fault::Type)}} let a{i}=a{i}.read();"
                        )
                        .unwrap();
                    }
                    args.push_str("Value::UNDEFINED,");
                    write!(records, "({i},&a{i}),").unwrap();
                }
            }
        }
        format!("{{{copies}turn.call({slot},&mut [{args}],&[{records}],{loan})}}")
    }
}
fn indirect(t: &Wire) -> bool {
    matches!(t,Wire::Record(s) if s.indirect())
}

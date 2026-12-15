// The fixture still calls the pinned PlanBuilder. Record its observable
// plan on both sides of selected operations, including deferred changes.
mod builder_inputs {
    use exact_plan::{asm::Asm, builder::PlanBuilder, Code, StrId, ThemeId, TypeKind, TypesId, Value};
    use std::{cell::RefCell, fs::File, io::Write, num::NonZeroU32};

    thread_local! {
        static FILE: RefCell<Option<File>> = const { RefCell::new(None) };
    }

    pub fn start(name: &str) {
        FILE.with(|f| f.replace(Some(File::create(format!("{name}.builder")).unwrap())));
    }

    fn blob(out: &mut Vec<u8>, bytes: &[u8]) {
        out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
        out.extend(bytes);
    }

    fn step<B>(
        builder: &mut PlanBuilder,
        kind: u8,
        mut args: Vec<u8>,
        run: impl FnOnce(&mut PlanBuilder) -> B,
        result: impl FnOnce(&PlanBuilder, &B, &mut Vec<u8>) -> (u32, u32),
    ) -> B {
        let before = builder.plan().encode();
        let value = run(builder);
        let (id, len) = result(builder, &value, &mut args);
        let mut row = vec![kind];
        blob(&mut row, &args);
        row.extend(id.to_le_bytes());
        row.extend(len.to_le_bytes());
        blob(&mut row, &before);
        blob(&mut row, &builder.plan().encode());
        FILE.with(|file| file.borrow_mut().as_mut().unwrap().write_all(&row).unwrap());
        value
    }

    fn ty(_: &PlanBuilder, id: &TypesId, _: &mut Vec<u8>) -> (u32, u32) {
        (id.0, 0)
    }

    pub trait Probe {
        fn trace_str(&mut self, s: &str) -> StrId;
        fn trace_primitive(&mut self, kind: TypeKind) -> TypesId;
        fn trace_list(&mut self, elem: TypesId) -> TypesId;
        fn trace_list_with_maximum(&mut self, elem: TypesId, max: Option<NonZeroU32>) -> TypesId;
        fn trace_option(&mut self, elem: TypesId) -> TypesId;
        fn trace_record(&mut self, name: &str, fields: &[(&str, TypesId)]) -> TypesId;
        fn trace_string_enum(&mut self, values: &[String]) -> TypesId;
        fn trace_code(&mut self, asm: Asm) -> Code;
        fn trace_constant(&mut self, value: &Value) -> Code;
        fn trace_query_param(&mut self, name: &str);
        fn trace_theme_entry(&mut self, name: &str, role: &str, value: &str) -> ThemeId;
        fn trace_theme_token(&mut self, name: &str, role: &str, value: &str, kind: u8, slices: &[&str]) -> ThemeId;
    }

    impl Probe for PlanBuilder {
        fn trace_str(&mut self, s: &str) -> StrId {
            step(self, 0, s.as_bytes().to_vec(), |b| b.str(s), |_, id, _| (id.0, 0))
        }
        fn trace_primitive(&mut self, kind: TypeKind) -> TypesId {
            step(self, 1, vec![kind as u8], |b| b.primitive(kind), ty)
        }
        fn trace_list(&mut self, elem: TypesId) -> TypesId {
            step(self, 2, elem.0.to_le_bytes().to_vec(), |b| b.list(elem), ty)
        }
        fn trace_list_with_maximum(&mut self, elem: TypesId, max: Option<NonZeroU32>) -> TypesId {
            let mut args = elem.0.to_le_bytes().to_vec();
            args.extend(max.map_or(0, NonZeroU32::get).to_le_bytes());
            step(self, 3, args, |b| b.list_with_maximum(elem, max), ty)
        }
        fn trace_option(&mut self, elem: TypesId) -> TypesId {
            step(self, 4, elem.0.to_le_bytes().to_vec(), |b| b.option(elem), ty)
        }
        fn trace_record(&mut self, name: &str, fields: &[(&str, TypesId)]) -> TypesId {
            let mut args = Vec::new();
            blob(&mut args, name.as_bytes());
            for (key, id) in fields {
                blob(&mut args, key.as_bytes());
                args.extend(id.0.to_le_bytes());
            }
            step(self, 5, args, |b| b.record(name, fields), ty)
        }
        fn trace_string_enum(&mut self, values: &[String]) -> TypesId {
            let mut args = Vec::new();
            for v in values {
                blob(&mut args, v.as_bytes());
            }
            step(self, 6, args, |b| b.string_enum(values), ty)
        }
        fn trace_code(&mut self, asm: Asm) -> Code {
            step(self, 7, vec![], |b| b.code(asm), |b, code, args| {
                args.extend(b.plan().code(*code));
                (code.offset, code.len)
            })
        }
        fn trace_constant(&mut self, value: &Value) -> Code {
            step(self, 8, value.to_bytes(), |b| b.constant(value), |_, c, _| (c.offset, c.len))
        }
        fn trace_query_param(&mut self, name: &str) {
            step(self, 9, name.as_bytes().to_vec(), |b| b.query_param(name), |_, _, _| (0, 0))
        }
        fn trace_theme_entry(&mut self, name: &str, role: &str, value: &str) -> ThemeId {
            step(self, 10, theme(name, role, value, 0, &[]), |b| b.theme_entry(name, role, value), |_, id, _| (id.0, 0))
        }
        fn trace_theme_token(&mut self, name: &str, role: &str, value: &str, kind: u8, slices: &[&str]) -> ThemeId {
            step(self, 11, theme(name, role, value, kind, slices), |b| b.theme_token(name, role, value, kind, slices), |_, id, _| (id.0, 0))
        }
    }

    fn theme(name: &str, role: &str, value: &str, kind: u8, slices: &[&str]) -> Vec<u8> {
        let mut args = vec![kind];
        for text in [name, role, value].iter().chain(slices) {
            blob(&mut args, text.as_bytes());
        }
        args
    }
}

#[derive(Default)]
struct SchemaLoan {
    bytes: Vec<u8>,
    declarations: Vec<u32>,
    fields: Vec<u32>,
}

impl SchemaLoan {
    fn len(&self) -> u32 {
        self.bytes.len().try_into().unwrap()
    }
    fn declaration(&mut self, kind: u32, name: &str, count: usize) {
        self.declarations.extend([
            kind,
            self.len(),
            name.len() as u32,
            self.fields.len() as u32 / 5,
            count as u32,
        ]);
        self.bytes.extend(name.bytes());
    }
    fn field(&mut self, name: &str, optional: bool, mut ty: &TypeRef) {
        let start = self.len();
        self.bytes.extend(name.bytes());
        let pos = self.len();
        loop {
            let code = match ty {
                TypeRef::Option { inner } => {
                    self.bytes.push(1);
                    ty = inner;
                    continue;
                }
                TypeRef::List { item, .. } => {
                    self.bytes.push(2);
                    ty = item;
                    continue;
                }
                TypeRef::Unit => 3,
                TypeRef::Bool => 4,
                TypeRef::Int { .. } => 5,
                TypeRef::Float { .. } => 6,
                TypeRef::Handle { .. } => 7,
                TypeRef::String { .. } => 8,
                TypeRef::Bytes { .. } => 9,
                TypeRef::Named { name } => {
                    self.bytes.push(10);
                    self.bytes.extend(name.bytes());
                    break;
                }
            };
            self.bytes.push(code);
            break;
        }
        self.fields.extend([
            start,
            name.len() as u32,
            optional as u32,
            pos,
            self.len() - pos,
        ]);
    }
    fn loan(fields: &[FieldDecl], loan: &mut Self) {
        for field in fields {
            loan.field(&field.name, field.optional, &field.ty)
        }
    }
    fn generate(schema: &exact_module_schema::ModuleSchema, id: &str, runtime: bool) -> String {
        let mut view = Self::default();
        for shape in &schema.shapes {
            view.declaration(1, &shape.name, shape.fields.len());
            Self::loan(&shape.fields, &mut view);
        }
        for e in &schema.enums {
            view.declaration(2, &e.name, e.members.len());
            for member in &e.members {
                view.field(&format!("{member:?}"), false, &TypeRef::Unit)
            }
        }
        for op in &schema.operations {
            view.declaration(3, &op.name, op.args.len());
            Self::loan(&op.args, &mut view);
            view.field("", false, &op.result);
        }
        let mut buf = vec![0; 4096];
        let mut flags = vec![0; view.declarations.len() / 5];
        loop {
            let n = ts_k_ffi::local::ffi::ts_generate(
                id.as_bytes(),
                &view.bytes,
                &view.declarations,
                &view.fields,
                runtime,
                &mut flags,
                &mut buf,
            )
            .unwrap();
            if n == -1 {
                buf.resize(buf.len() * 2, 0);
                continue;
            }
            buf.truncate(n.try_into().unwrap());
            return String::from_utf8(buf).unwrap();
        }
    }
}

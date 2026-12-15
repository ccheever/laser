use crate::*;
use exact_module_schema::{FieldDecl, PredicateTerm, ResourceKey, SLICE_PREDICATE};

impl Store {
    fn ty(&self, pkg: u64, t: &TypeRef) -> u64 {
        let flags = |a: bool, b: bool| a as u64 + 2 * b as u64;
        match t {
            TypeRef::Unit => self.call(71, &[0]),
            TypeRef::Bool => self.call(71, &[1]),
            TypeRef::Int { min, max } => self.call(
                71,
                &[
                    2,
                    min.unwrap_or_default() as u64,
                    max.unwrap_or_default() as u64,
                    flags(min.is_some(), max.is_some()),
                ],
            ),
            TypeRef::Float { min, max } => self.call(
                71,
                &[
                    3,
                    min.unwrap_or_default().to_bits(),
                    max.unwrap_or_default().to_bits(),
                    flags(min.is_some(), max.is_some()),
                ],
            ),
            TypeRef::String { max_bytes } => {
                self.call(71, &[4, max_bytes.map_or(u64::MAX, u64::from)])
            }
            TypeRef::Bytes { max_bytes } => {
                self.call(71, &[5, max_bytes.map_or(u64::MAX, u64::from)])
            }
            TypeRef::Option { inner } => self.call(71, &[6, 0, 0, 0, self.ty(pkg, inner)]),
            TypeRef::List { item, max_len } => self.call(
                71,
                &[
                    7,
                    max_len.map_or(u64::MAX, u64::from),
                    0,
                    0,
                    self.ty(pkg, item),
                ],
            ),
            TypeRef::Handle { .. } => self.call(71, &[8]),
            TypeRef::Named { name } => self.call(71, &[9, 0, 0, 0, self.name(name), pkg]),
        }
    }
    fn fields(&self, pkg: u64, parent: u64, fields: &[FieldDecl]) {
        for f in fields {
            self.call(
                72,
                &[
                    parent,
                    self.name(&f.name),
                    self.ty(pkg, &f.ty),
                    f.optional as u64,
                ],
            );
        }
    }
    pub fn value(&self, parent: u64, key: u64, v: &Json) -> u64 {
        self.write_value(parent, key, v, false)
    }
    pub fn write_value(&self, parent: u64, key: u64, v: &Json, temporary: bool) -> u64 {
        let symbol = |s: &str| {
            if temporary {
                self.temporary(s)
            } else {
                self.name(s)
            }
        };
        let (kind, raw, n) = match v {
            Json::Null => (0, 0, 0),
            Json::Bool(b) => (1, *b as u64, 0),
            Json::Number(m) if m.is_u64() => (3, m.as_u64().unwrap(), 0),
            Json::Number(m) if m.is_i64() => (2, m.as_i64().unwrap() as u64, 0),
            Json::Number(m) => (4, m.as_f64().unwrap().to_bits(), 0),
            Json::String(s) => (5, symbol(s), s.len()),
            Json::Array(a) => (6, 0, a.len()),
            Json::Object(o) => (7, 0, o.len()),
        };
        let row = self.call(
            73,
            &[
                parent,
                key,
                kind,
                raw,
                n as u64,
                v.as_f64().unwrap_or_default().to_bits(),
            ],
        );
        match v {
            Json::Array(a) => {
                for (i, elem) in a.iter().enumerate() {
                    self.write_value(row, i as u64, elem, temporary);
                }
            }
            Json::Object(o) => {
                for (k, val) in o {
                    self.write_value(row, symbol(k), val, temporary);
                }
            }
            _ => (),
        }
        row
    }
    pub fn json(&self, p: u64) -> Json {
        let raw = self.get(p, 3);
        let children = || self.after(73, p);
        match self.get(p, 2) {
            0 => Json::Null,
            1 => Json::Bool(raw != 0),
            2 => Json::from(raw as i64),
            3 => Json::from(raw),
            4 => Json::from(f64::from_bits(raw)),
            5 => Json::String(self.text(raw)),
            6 => Json::Array(children().map(|i| self.json(i)).collect()),
            7 => Json::Object(
                children()
                    .map(|i| (self.text(self.get(i, 1)), self.json(i)))
                    .collect(),
            ),
            _ => unreachable!(),
        }
    }
    pub fn arguments_at(&self, pending: u64) -> BTreeMap<String, Json> {
        self.after(73, self.get(pending, 2))
            .map(|p| (self.text(self.get(p, 1)), self.json(p)))
            .collect()
    }
    pub fn arguments(&self, args: &BTreeMap<String, Json>, bytes: &ByteArgs) -> u64 {
        let row = self.call(73, &[0, 0, 7, 0, args.len() as u64]);
        // Finish a contiguous tree before recording any scope matches.
        let mut strings = Vec::new();
        for (name, v) in args {
            let item = self.write_value(row, self.temporary(name), v, true);
            if let Some(s) = v.as_str() {
                strings.push((s, self.get(item, 3)));
            }
        }
        for (s, symbol) in strings {
            for i in self.rows(120) {
                let prefix = self.text(self.get(i, 1));
                let mut scratch = vec![0; s.len()];
                let ok = native::door_path(prefix.as_bytes(), s.as_bytes(), &mut scratch).unwrap();
                self.call(122, &[self.get(i, 0), 1, symbol, ok as u64]);
            }
            for i in self.rows(121) {
                let ok = native::door_origin(
                    s.as_bytes(),
                    self.text(self.get(i, 1)).as_bytes(),
                    self.text(self.get(i, 2)).as_bytes(),
                    u32::try_from(self.get(i, 3)).unwrap(),
                )
                .unwrap();
                self.call(122, &[self.get(i, 0), 2, symbol, ok as u64]);
            }
        }
        for (name, buf) in bytes {
            self.call(74, &[row, self.name(name), buf.len() as u64]);
        }
        row
    }
    pub fn spec(&self, parent: u64, g: &GrantSpec) -> [u64; 4] {
        match g {
            GrantSpec::Capability { name } => [parent, self.name(name), 0, 0],
            GrantSpec::PathPrefix { capability, arg } => {
                [parent, self.name(capability), 1, self.name(arg)]
            }
            GrantSpec::UrlOrigin { capability, arg } => {
                [parent, self.name(capability), 2, self.name(arg)]
            }
        }
    }
    pub fn schema(&self, s: &ModuleSchema) {
        let pkg = self.name(&s.package_id);
        self.call(81, &[pkg]);
        for shape in &s.shapes {
            let p = self.call(77, &[pkg, self.name(&shape.name)]);
            self.fields(pkg, p, &shape.fields);
        }
        for e in &s.enums {
            let p = self.call(76, &[pkg, self.name(&e.name)]);
            for m in &e.members {
                self.call(78, &[p, self.name(m)]);
            }
        }
        for sl in &s.slices {
            let slice = self.name(&sl.name);
            let owner = self.call(89, &[pkg, slice]);
            for g in &sl.grants {
                self.call(88, &self.spec(owner, g));
            }
        }
        for op in &s.operations {
            let flags = (op.affinity == ExecutionAffinity::Main) as u64
                + 2 * op.requires_user_activation as u64
                + 4 * op.requires_foreground as u64
                + 8 * op.retain_lease_across_callbacks as u64
                + 16 * op.contention as u64;
            let p = self.call(
                82,
                &[
                    pkg,
                    self.name(&op.name),
                    self.name(&op.slice),
                    flags,
                    op.durable.map_or(0, |v| v as u64 + 1),
                    self.ty(pkg, &op.result),
                ],
            );
            self.fields(pkg, p, &op.args);
            for g in &op.grants {
                self.call(88, &self.spec(p, g));
            }
            let packed = (&s.package_id, op).ms_bytes();
            let keys =
                schema::fields(&schema::call(dependency::ms_effective_resources, &packed).unwrap());
            for pair in keys.chunks_exact(2) {
                self.call(
                    94,
                    &[
                        p,
                        self.resource(&ResourceKey::new(pair[0].clone(), pair[1].clone())),
                    ],
                );
            }
            for cb in &op.callbacks {
                for name in &cb.allowed_reentrant_ops {
                    self.call(95, &[p, self.name(name)]);
                }
            }
        }
        for root in &s.activation_roots {
            self.call(
                98,
                &[
                    pkg,
                    self.name(&root.id),
                    (root.kind == ActivationKind::Boot) as u64,
                    root.prewarm_safe as u64,
                ],
            );
        }
    }
    pub fn invalid(&self, status: u64) -> DoorError {
        let mut field = self.text(self.answer(1));
        let ty = self.answer(0);
        let v = self.answer(2);
        if (4..=20).contains(&status) {
            let mut parent = self.answer(3);
            while parent != 0 {
                let key = self.get(parent, 1);
                parent = self.get(parent, 0);
                if parent != 0 && self.get(parent, 2) == 7 {
                    field = reason(41, 0, 0, &self.text(key), &field, "");
                }
                if parent == 0 && key != 0 {
                    field = reason(41, 0, 0, &self.text(key), &field, "");
                }
            }
        }
        let reason = match status {
            3 => reason(status, v, self.answer(3), "", "", ""),
            12 | 14 | 16 => reason(status, self.get(v, 4), self.get(ty, 1), "", "", ""),
            7 | 8 => {
                let bound = self.get(ty, status - 6);
                let code = if self.get(ty, 0) == 2 { 39 } else { 40 };
                let value = self.get(v, if code == 39 { 3 } else { 5 });
                reason(
                    status,
                    0,
                    0,
                    &reason(code, value, 0, "", "", ""),
                    &reason(code, bound, 0, "", "", ""),
                    "",
                )
            }
            18 | 20 => reason(status, 0, 0, &self.text(self.get(ty, 4)), "", ""),
            19 => reason(
                19,
                0,
                0,
                &store::debug_string(&self.text(self.get(v, 3))),
                &self.text(self.get(ty, 4)),
                "",
            ),
            1..=21 => reason(status, 0, 0, "", "", ""),
            _ => panic!("invalid status {status}"),
        };
        DoorError::InvalidArgument { field, reason }
    }
}
#[cfg(test)]
pub(crate) fn validate_json_value(
    schema: &ModuleSchema,
    field: &str,
    ty: &TypeRef,
    val: &Json,
) -> Result<(), DoorError> {
    let k = Store::default();
    k.schema(schema);
    let status = k.call(
        75,
        &[
            k.ty(k.name(&schema.package_id), ty),
            k.value(0, k.name(field), val),
            k.name(field),
        ],
    );
    if status == 0 {
        Ok(())
    } else {
        Err(k.invalid(status))
    }
}

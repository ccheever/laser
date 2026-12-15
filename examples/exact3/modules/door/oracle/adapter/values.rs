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
        let (kind, raw, n) = match v {
            Json::Null => (0, 0, 0),
            Json::Bool(b) => (1, *b as u64, 0),
            Json::Number(m) if m.is_u64() => (3, m.as_u64().unwrap(), 0),
            Json::Number(m) if m.is_i64() => (2, m.as_i64().unwrap() as u64, 0),
            Json::Number(m) => (4, m.as_f64().unwrap().to_bits(), 0),
            Json::String(s) => (5, self.name(s), s.len()),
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
                    self.value(row, i as u64, elem);
                }
            }
            Json::Object(o) => {
                for (k, val) in o {
                    self.value(row, self.name(k), val);
                }
            }
            _ => (),
        }
        row
    }
    pub fn arguments(
        &self,
        args: &BTreeMap<String, Json>,
        bytes: &ByteArgs,
        grants: &SessionGrants,
    ) -> u64 {
        let row = self.call(73, &[0, 0, 7, 0, args.len() as u64]);
        for (name, v) in args {
            self.value(row, self.name(name), v);
            if let Some(s) = v.as_str() {
                for (cap, prefixes) in &grants.path_prefixes {
                    for prefix in prefixes {
                        let parts = prefix.components();
                        let mut path = parts.join("/");
                        if parts.len() == 1 {
                            path.push('/');
                        }
                        let mut scratch = vec![0; s.len()];
                        if native::door_path(path.as_bytes(), s.as_bytes(), &mut scratch).unwrap() {
                            self.call(87, &[self.name(cap), 1, self.name(s)]);
                        }
                    }
                }
                for (cap, origins) in &grants.url_origins {
                    for o in origins {
                        if native::door_origin(
                            s.as_bytes(),
                            o.scheme.as_bytes(),
                            o.host.as_bytes(),
                            o.port.into(),
                        )
                        .unwrap()
                        {
                            self.call(87, &[self.name(cap), 2, self.name(s)]);
                        }
                    }
                }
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
            for provider in &s.providers {
                for t in &provider.targets {
                    let p = self.call(
                        83,
                        &[
                            pkg,
                            self.name(&provider.name),
                            slice,
                            t.target as u64,
                            t.supported as u64,
                            self.name(t.binding.as_deref().unwrap_or("")),
                            self.name(t.refusal_reason.as_deref().unwrap_or("")),
                        ],
                    );
                    for pred in &t.predicates {
                        let id = self.call(
                            90,
                            &[
                                p,
                                self.name(&pred.field),
                                (pred.field == SLICE_PREDICATE) as u64,
                            ],
                        );
                        for v in &pred.allowed_values {
                            self.call(115, &[id, self.name(v)]);
                        }
                    }
                }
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
            for key in &op.resources {
                self.edge(p, self.resource(key));
            }
            for key in &op.coordinators {
                self.edge(
                    p,
                    self.resource(&ResourceKey::new(
                        format!("coordinator:{}", s.package_id),
                        key,
                    )),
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
    pub fn term(&self, t: PredicateTerm) -> (u64, u64) {
        match t {
            PredicateTerm::RequestField { field } => (1, self.name(&field)),
            PredicateTerm::ReplyField { field } => (2, self.name(&field)),
            PredicateTerm::IntLit { value } => (0, self.value(0, 0, &value.into())),
            PredicateTerm::StrLit { value } => (0, self.value(0, 0, &value.into())),
            PredicateTerm::BoolLit { value } => (0, self.value(0, 0, &value.into())),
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
                    field = format!("{}.{field}", self.text(key));
                }
                if parent == 0 && key != 0 {
                    field = format!("{}.{field}", self.text(key));
                }
            }
        }
        let reason = match status {
            1 => "a byte buffer is passed only for a bytes argument".into(),
            2 => "passed more than once".into(),
            3 => format!("byte length {v} exceeds max_bytes {}", self.answer(3)),
            4 => "missing required field".into(),
            5 => "expected bool".into(),
            6 => "expected integer".into(),
            7 | 8 => {
                let bound = self.get(ty, status - 6);
                let desc = if status == 7 {
                    "below minimum"
                } else {
                    "above maximum"
                };
                if self.get(ty, 0) == 2 {
                    format!("{} is {desc} {}", self.get(v, 3) as i64, bound as i64)
                } else {
                    format!(
                        "{} is {desc} {}",
                        f64::from_bits(self.get(v, 5)),
                        f64::from_bits(bound)
                    )
                }
            }
            9 => "expected finite number".into(),
            10 => "must be finite".into(),
            11 => "expected string".into(),
            12 => format!(
                "string length {} exceeds max_bytes {}",
                self.get(v, 4),
                self.get(ty, 1)
            ),
            13 => "expected byte array".into(),
            14 => format!(
                "byte length {} exceeds max_bytes {}",
                self.get(v, 4),
                self.get(ty, 1)
            ),
            15 => "expected list".into(),
            16 => format!(
                "list length {} exceeds max_len {}",
                self.get(v, 4),
                self.get(ty, 1)
            ),
            17 => "expected handle id".into(),
            18 => format!("expected enum {} string", self.text(self.get(ty, 4))),
            19 => format!(
                "{:?} is not a member of enum {}",
                self.text(self.get(v, 3)),
                self.text(self.get(ty, 4))
            ),
            20 => format!("expected object for shape {}", self.text(self.get(ty, 4))),
            21 => "missing required argument".into(),
            _ => panic!("invalid status {status}"),
        };
        DoorError::InvalidArgument { field, reason }
    }
}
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

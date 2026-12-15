// Project K's fixed, typed declaration into the external schema types.
// Scalar slots carry an enum tag plus a value or two UTF-8 offsets.
use super::*;
struct Tape {
    bytes: Vec<u8>,
    slots: std::vec::IntoIter<[u32; 3]>,
}
impl Tape {
    fn new(initial: bool) -> Self {
        let mut bytes = vec![0; 8192];
        let n = if initial {
            clip_initial(&mut bytes)
        } else {
            clip_schema(&mut bytes)
        }
        .unwrap();
        bytes.truncate(n as usize);
        // Even a one-byte scalar cannot occupy more than three words.
        let mut words = vec![0; 3 * bytes.len()];
        let count = clip_declaration(initial, &mut words).unwrap() as usize;
        assert!(count > 0);
        let slots = words[..count]
            .chunks_exact(3)
            .map(|s| [s[0], s[1], s[2]])
            .collect::<Vec<_>>()
            .into_iter();
        Self { bytes, slots }
    }
    fn take(&mut self, tag: u32) -> [u32; 3] {
        let s = self.slots.next().unwrap();
        assert_eq!(s[0], tag);
        s
    }
    fn list<T>(&mut self, mut f: impl FnMut(&mut Self) -> T) -> Vec<T> {
        let n = self.take(1)[1];
        (0..n).map(|_| f(self)).collect()
    }
    fn empty<T>(&mut self) -> Vec<T> {
        assert_eq!(self.take(1)[1], 0);
        vec![]
    }
    fn none<T>(&mut self) -> Option<T> {
        self.take(7);
        None
    }
    fn flag(&mut self) -> bool {
        match self.slots.next().unwrap()[0] {
            8 => true,
            12 => false,
            _ => unreachable!(),
        }
    }
    fn text(&mut self) -> String {
        let [_, a, b] = self.take(6);
        String::from_utf8(self.bytes[a as usize..b as usize].to_vec()).unwrap()
    }
    fn opt(&mut self) -> Option<String> {
        if self.slots.as_slice()[0][0] == 7 {
            self.none()
        } else {
            Some(self.text())
        }
    }
    fn target(&mut self) -> Target {
        let s = self.text();
        Target::ALL.into_iter().find(|t| t.as_str() == s).unwrap()
    }
    fn ty(&mut self) -> TypeRef {
        match self.text().as_str() {
            "unit" => TypeRef::Unit,
            "named" => TypeRef::Named { name: self.text() },
            "option" => TypeRef::Option {
                inner: Box::new(self.ty()),
            },
            "string" => TypeRef::String {
                max_bytes: self.none(),
            },
            "bytes" => TypeRef::Bytes {
                max_bytes: Some(self.take(9)[1]),
            },
            _ => unreachable!(),
        }
    }
    fn field(&mut self) -> FieldDecl {
        FieldDecl {
            name: self.text(),
            ty: self.ty(),
            optional: self.flag(),
            doc: self.text(),
        }
    }
    fn support(&mut self) -> TargetSupport {
        TargetSupport {
            target: self.target(),
            supported: self.flag(),
            min_os: self.opt(),
            refusal_reason: self.opt(),
            binding: self.opt(),
            predicates: self.empty(),
            receipt_class: {
                assert_eq!(self.text(), "unattended");
                ReceiptClass::Unattended
            },
        }
    }
    fn op(&mut self) -> OperationDecl {
        OperationDecl {
            name: self.text(),
            slice: self.text(),
            affinity: {
                assert_eq!(self.text(), "pool");
                ExecutionAffinity::Pool
            },
            sync_from_owner: self.flag(),
            args: self.list(Self::field),
            result: self.ty(),
            errors: self.list(Self::text),
            resources: self.list(|t| ResourceKey::new(t.text(), t.text())),
            coordinators: self.empty(),
            contention: {
                assert_eq!(self.text(), "queue");
                ContentionPolicy::Queue
            },
            retain_lease_across_callbacks: self.flag(),
            callbacks: self.empty(),
            durable: self.none(),
            grants: self.list(|t| {
                assert_eq!(t.text(), "capability");
                GrantSpec::Capability { name: t.text() }
            }),
            requires_user_activation: self.flag(),
            requires_foreground: self.flag(),
            doc: self.text(),
        }
    }
}
pub fn schema() -> ModuleSchema {
    let mut t = Tape::new(false);
    let schema = ModuleSchema {
        package_id: t.text(),
        kind: {
            assert_eq!(t.text(), "first-party");
            ModuleKind::FirstParty
        },
        version: t.text(),
        doc: t.text(),
        allowed_profiles: t.empty(),
        coordinators: t.empty(),
        shapes: t.list(|t| ShapeDecl {
            name: t.text(),
            fields: t.list(Tape::field),
            doc: t.text(),
        }),
        enums: t.empty(),
        slices: t.list(|t| SliceDecl {
            name: t.text(),
            link_unit: t.text(),
            shared_rust_core: t.opt(),
            host_services: t.empty(),
            grants: t.empty(),
            contributions: t.empty(),
            required_config_keys: t.empty(),
            doc: t.text(),
        }),
        providers: t.list(|t| ProviderDecl {
            name: t.text(),
            default_for_targets: t.list(Tape::target),
            targets: t.list(Tape::support),
            contributions: t.empty(),
            required_config_keys: t.empty(),
        }),
        operations: t.list(Tape::op),
        published_values: t.empty(),
        streams: t.empty(),
        views: t.empty(),
        activation_roots: t.empty(),
    };
    assert_eq!(t.slots.len(), 0);
    schema
}
pub(super) fn initial() -> ReducerState {
    let mut t = Tape::new(true);
    let state = ReducerState {
        session: json!({"html":t.opt(),"text":t.opt()}),
        durable: json!({}),
    };
    assert_eq!(t.slots.len(), 0);
    state
}

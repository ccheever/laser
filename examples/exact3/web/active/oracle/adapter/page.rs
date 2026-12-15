// The foreign lowering objects cannot cross the generated ABI. The
// session owns the selection and maps numeric handles to these loans.
type PageSession = k::page::host::Session;

struct BindingLoans {
    index: std::cell::RefCell<PageSession>,
    binding_values: Vec<Expr>,
}

#[cfg(test)]
impl BindingLoans {
    // The original standalone handler test inserts synthetic slot reads.
    fn insert(&mut self, (site, prop): (u32, PropId), value: Expr) {
        let mut reads = BTreeSet::new();
        value.slots(&mut reads);
        let deps: Vec<_> = reads.into_iter().collect();
        assert!(self
            .index
            .get_mut()
            .binding(
                0,
                site,
                prop as u32,
                narrow(self.binding_values.len()),
                false,
                &deps
            )
            .unwrap());
        self.binding_values.push(value);
    }
}

pub(crate) struct Active {
    bindings: BindingLoans,
    handler_values: Vec<Handler>,
    derive_guards: Option<Vec<DeriveGuard>>,
}

impl Default for Active {
    fn default() -> Self {
        let mut index = PageSession::new(1).unwrap();
        index.create(0).unwrap();
        Self {
            bindings: BindingLoans {
                index: index.into(),
                binding_values: vec![],
            },
            handler_values: vec![],
            derive_guards: None,
        }
    }
}

// Materialize just the ordered projection requested by the caller.
// Every handle belongs to the same instance as the lowered values.
fn projected(index: &mut PageSession, table: u32) -> Vec<u32> {
    let mut out = vec![0; 24];
    loop {
        match index.rows(0, table, &mut out).unwrap() {
            -1 => out.resize(out.len().checked_mul(2).unwrap(), 0),
            n => {
                out.truncate(usize::try_from(n).unwrap());
                return out;
            }
        }
    }
}
fn literal(index: &mut PageSession, table: u32, key: u32) -> String {
    let mut bytes = vec![0; 32];
    loop {
        match index.text(0, table, key, &mut bytes).unwrap() {
            -1 => bytes.resize(bytes.len().checked_mul(2).unwrap(), 0),
            n => {
                bytes.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(bytes).unwrap();
            }
        }
    }
}

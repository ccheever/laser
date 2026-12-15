use ses_bindings as k;

#[derive(Default)]
pub(crate) struct Permit(AtomicU8);

impl Permit {
    fn change(&self, next: u8) -> bool {
        self.0
            .try_update(
                Ordering::Relaxed,
                Ordering::Relaxed,
                |before| match k::ses_paint_publish(before, next).unwrap() {
                    0 => None,
                    state => Some(state),
                },
            )
            .is_ok()
    }
    pub fn superseded(&self) -> bool {
        k::ses_paint_publish(self.0.load(Ordering::Relaxed), 0).unwrap() != 0
    }
    pub fn publish(&self) -> bool {
        self.change(2)
    }
}

#[derive(Default)]
struct Queue {
    row: [u32; 7],
    bytes: Vec<u8>,
    previous: Weak<Permit>,
    design: Option<(PathBuf, exact_forma::EditNames)>,
    #[cfg(test)]
    reads: usize,
    #[cfg(test)]
    resolutions: usize,
    #[cfg(test)]
    supersessions: usize,
}

impl Queue {
    fn offered(&mut self, app: Option<&Path>, op: &Op) -> Option<(String, Target, Edit)> {
        let (host, edit, guard) = match op {
            Op::Host { host, record } => {
                let edit = match serde_json::from_value(record.clone()).ok()? {
                    Record::SetStyle {
                        test_id,
                        property,
                        value,
                    } => Edit::Style(Some(test_id), property, value),
                    token @ Record::SetToken { .. } => Edit::Token(token),
                    _ => return None,
                };
                (host, edit, false)
            }
            Op::EditStyle {
                host: Some(host),
                test_id,
                property,
                value,
                expect,
            } => (
                host,
                Edit::Style(test_id.clone(), property.clone(), value.clone()),
                expect.is_some(),
            ),
            Op::EditHostToken {
                host,
                name,
                value,
                range,
            } => (
                host,
                Edit::Token(Record::SetToken {
                    name: name.clone(),
                    value: value.clone(),
                    range: range.clone(),
                }),
                false,
            ),
            _ => return None,
        };
        let (token, valid, bytes) = match &edit {
            Edit::Style(_, property, value) => {
                (false, crate::edit::valid_offer(property, value), &[][..])
            }
            Edit::Token(Record::SetToken { value, .. }) => (true, true, value.as_bytes()),
            _ => return None,
        };
        let tag = k::ses_paint_offer(
            &self.row,
            &self.bytes,
            host.as_bytes(),
            token,
            guard,
            valid,
            self.previous.strong_count() != 0,
            self.design.is_some(),
            bytes,
        )
        .unwrap();
        let target = match (tag, &edit) {
            (1, Edit::Style(id, property, _)) => {
                self.design = None;
                Target::Style(id.clone(), property.clone())
            }
            (2 | 3, Edit::Token(Record::SetToken { name, .. })) => {
                if tag == 3 {
                    self.design = None;
                }
                self.declaration(app?, name)?
            }
            _ => return None,
        };
        Some((host.clone(), target, edit))
    }
    fn record(&mut self, host: &str, target: Target, permit: &Arc<Permit>) {
        let (kind, key, property, line, col, end) = match &target {
            Target::Style(id, prop) => (
                if id.is_some() { 2 } else { 1 },
                id.as_deref().unwrap_or("").as_bytes(),
                prop.as_bytes(),
                0,
                0,
                0,
            ),
            Target::Design(path, s) => (
                3,
                path.as_os_str().as_encoded_bytes(),
                &[][..],
                s.line,
                s.col,
                s.end_col,
            ),
        };
        let n = host.len() + key.len() + property.len();
        if self.bytes.len() < n {
            self.bytes.resize(n, 0)
        }
        let action = k::ses_paint_record(
            &mut self.row,
            &mut self.bytes,
            host.as_bytes(),
            kind,
            key,
            property,
            line,
            col,
            end,
        )
        .unwrap();
        assert!(matches!(action, 1 | 2));
        if action == 2 {
            if let Some(prior) = self.previous.upgrade() {
                #[cfg(test)]
                {
                    self.supersessions += 1;
                }
                prior.change(1);
            }
        }
        self.previous = Arc::downgrade(permit);
    }
    fn barrier(&mut self) {
        assert!(k::ses_paint_barrier(&mut self.row).unwrap());
        self.previous = Weak::new();
        self.design = None;
    }
}

use ses_bindings as k;

// Only Permit keeps the edit live. The queue retains the cell, never
// the Permit. Its observer can therefore see the last actor drop.
#[derive(Clone)]
struct Observer {
    cell: Arc<Mutex<k::SesPermit>>,
    generation: u64,
}
impl Observer {
    fn claim(&self, request: u32) -> bool {
        let mut cell = self.cell.lock().unwrap();
        k::ses_jobs_claim(std::slice::from_mut(&mut *cell), self.generation, request).unwrap()
    }
}

pub(crate) struct Permit(Observer);
impl Permit {
    fn issue(queue: &mut Queue) -> Arc<Self> {
        let cell = k::ses_jobs_permit(queue.generation).unwrap();
        queue.generation = cell.generation;
        Arc::new(Self(Observer {
            generation: cell.generation,
            cell: Arc::new(Mutex::new(cell)),
        }))
    }
    pub fn superseded(&self) -> bool {
        self.0.claim(0)
    }
    pub fn publish(&self) -> bool {
        self.0.claim(2)
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        assert!(self.0.claim(3));
    }
}

#[derive(Default)]
struct Queue {
    row: [u32; 7],
    bytes: Vec<u8>,
    previous: Option<Observer>,
    generation: u64,
    design: Option<Capture>,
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
        let live = self.previous.as_ref().is_some_and(|p| p.claim(4));
        let tag = k::ses_paint_offer(
            &self.row,
            &self.bytes,
            host.as_bytes(),
            token,
            guard,
            valid,
            live,
            self.design.is_some(),
            bytes,
        )
        .unwrap();
        self.cache(tag, live);
        let target = match (tag, &edit) {
            (1, Edit::Style(id, property, _)) => Target::Style(id.clone(), property.clone()),
            (2 | 3, Edit::Token(Record::SetToken { name, .. })) => self.declaration(app?, name)?,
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
            if let Some(prior) = self.previous.as_ref().filter(|p| p.claim(4)) {
                #[cfg(test)]
                {
                    self.supersessions += 1;
                }
                prior.claim(1);
            }
        }
        self.previous = Some(permit.0.clone());
    }
    fn barrier(&mut self) {
        assert!(k::ses_paint_barrier(&mut self.row).unwrap());
        self.previous = None;
        self.cache(0, false);
    }
}

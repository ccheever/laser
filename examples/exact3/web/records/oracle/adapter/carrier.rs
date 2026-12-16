use exact_diag::{Action, Applicability, Class, Diagnostic, Fix, HostFact, Id, Range, Severity};

// One stack-local host table per synchronous invocation. Replies are
// delivered to this owner before the result buffer can be retried.
pub(crate) struct Effects {
    state: [u64; 5],
    pub op: u32,
}
impl Effects {
    pub fn new(op: u32) -> Self {
        let mut state = [0; 5];
        let first = k::web_records_step(op, 1, 0, 1, 0, u32::MAX, 0, &mut state).unwrap();
        assert_eq!(first, op as i64);
        Self { state, op }
    }
    pub fn complete(&mut self, status: u32, count: usize) {
        let next = k::web_records_step(
            self.op,
            self.state[1],
            self.state[0],
            1,
            status,
            count.try_into().unwrap(),
            count as u64,
            &mut self.state,
        )
        .unwrap();
        self.op = next.try_into().unwrap();
    }
    pub fn status(&self) -> u64 {
        self.state[4]
    }
    pub fn read(mut self, path: &Path) -> (bool, Vec<u8>) {
        assert!(matches!(self.op, 1..=3));
        let (status, data) = match std::fs::read(path) {
            Ok(bytes) => (0, bytes),
            Err(error) => (2, error.to_string().into_bytes()),
        };
        self.complete(status, data.len());
        assert_eq!(self.op, 0);
        (self.status() == 0, data)
    }
}

// Consume the fixed field order of K's diagnostic and usage writers.
// Empty vectors have no scalar payload. Null tags distinguish absence
// from an empty string. No Rust JSON deserializer is involved.
pub(crate) struct Fields {
    pool: Vec<u8>,
    cells: std::vec::IntoIter<u64>,
}
impl Fields {
    pub(crate) fn record(data: &[u8]) -> Self {
        let mut cells = vec![0; 128];
        let mut pool = vec![0; data.len()];
        loop {
            let n = k::web_records_build_fields(data, &mut cells, &mut pool).unwrap();
            if n == -1 {
                cells.resize(cells.len().checked_mul(2).unwrap(), 0);
                continue;
            }
            cells.truncate(usize::try_from(n).unwrap());
            return Self {
                pool,
                cells: cells.into_iter(),
            };
        }
    }

    fn new(data: &[u8]) -> Self {
        let mut pool = vec![0; data.len()];
        let mut cells = vec![0; 128];
        let n = k::web_records_leaves(data, &mut cells, &mut pool).unwrap();
        cells.truncate(usize::try_from(n).unwrap());
        Self {
            pool,
            cells: cells.into_iter(),
        }
    }
    fn scalar(&mut self, tag: u64) -> u64 {
        assert_eq!(self.cells.next(), Some(tag));
        self.cells.next().unwrap()
    }
    pub(crate) fn number(&mut self) -> u64 {
        self.scalar(9)
    }
    pub(crate) fn text(&mut self) -> String {
        let span = self.scalar(6);
        String::from_utf8(self.pool[span as u32 as usize..(span >> 32) as usize].to_vec()).unwrap()
    }
    pub(crate) fn absent(&mut self) -> bool {
        if self.cells.as_slice()[0] != 7 {
            return false;
        }
        self.scalar(7);
        true
    }
    pub(crate) fn optional(&mut self) -> Option<String> {
        (!self.absent()).then(|| self.text())
    }
    fn argv(&mut self) -> Vec<String> {
        (0..6).map(|_| self.text()).collect()
    }
    fn applicability(&mut self) -> Applicability {
        assert_eq!(self.text(), "none");
        Applicability::None
    }
    fn finding(&mut self) -> Diagnostic {
        let id = self.text();
        let class = match self.text().as_str() {
            "finding" => Class::Finding,
            "environment" => Class::Environment,
            "usage" => Class::Usage,
            "internal" => Class::Internal,
            _ => unreachable!(),
        };
        let severity = match self.text().as_str() {
            "error" => Severity::Error,
            "warning" => Severity::Warning,
            _ => unreachable!(),
        };
        let message = self.text();
        let range = (!self.absent()).then(|| Range {
            file: self.text(),
            start: self.number() as usize,
            end: self.number() as usize,
            line: self.number() as usize,
            column: self.number() as usize,
        });
        let (lost, expected, actual) = (self.optional(), self.optional(), self.optional());
        let host_fact = self.optional().map(|host| HostFact {
            host,
            fact: self.text(),
        });
        let title = self.text();
        let applicability = self.applicability();
        assert_eq!(self.text(), "command");
        let action = Action::Command { argv: self.argv() };
        Diagnostic {
            id,
            class,
            severity,
            message,
            range,
            lost,
            expected,
            actual,
            related: vec![],
            host_fact,
            fixes: vec![Fix {
                title,
                applicability,
                action,
            }],
            doc: self.text(),
            consequences: vec![],
        }
    }
}
pub(crate) fn unpack(data: &[u8]) -> Diagnostic {
    let mut fields = Fields::new(data);
    let result = fields.finding();
    assert_eq!(fields.cells.len(), 0);
    result
}
pub fn usage(message: impl Into<String>) -> exact_op::Envelope {
    let msg = message.into();
    let separate = msg.len() >= PART;
    let field = if separate { "" } else { &msg };
    let data =
        bytes(|dst| k::web_usage(field.as_bytes(), env!("CARGO_PKG_VERSION").as_bytes(), dst));
    let mut f = Fields::new(&data);
    let envelope = f.number() as u32;
    let verb = f.optional();
    assert_eq!(f.text(), "usage");
    let exit_code = f.number() as i32;
    assert!(f.absent());
    let mut findings = vec![f.finding()];
    if separate {
        findings[0].message = parts("", &msg).0;
    }
    let next = vec![exact_op::Next {
        argv: f.argv(),
        why: f.text(),
        applicability: f.applicability(),
    }];
    let (tool, version) = (f.text(), f.text());
    assert!(f.absent());
    let receipt = exact_op::Receipt {
        tool,
        version,
        argv: vec![],
        input: serde_json::Value::Null,
        elapsed_ms: f.number(),
    };
    assert_eq!(f.cells.len(), 0);
    exact_op::Envelope {
        envelope,
        verb,
        verdict: exact_op::Verdict::Usage,
        exit_code,
        result: serde_json::Value::Null,
        findings,
        next,
        artifacts: vec![],
        text: String::new(),
        receipt,
    }
}

pub(crate) fn range(data: &[u8]) -> Range {
    let mut f = Fields::new(data);
    let r = Range {
        file: f.text(),
        start: f.number() as usize,
        end: f.number() as usize,
        line: f.number() as usize,
        column: f.number() as usize,
    };
    assert_eq!(f.cells.len(), 0);
    r
}

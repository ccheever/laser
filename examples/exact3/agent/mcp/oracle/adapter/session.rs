fn number(v: &Value) -> usize {
    usize::try_from(v.as_u64().unwrap()).expect("host count does not fit usize")
}
fn text(v: &Value) -> String {
    v.as_str().unwrap().to_owned()
}
fn optional(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}
fn ty(t: Type) -> u32 {
    match t {
        Type::Text => 1,
        Type::Int => 2,
        Type::Bool => 3,
    }
}
fn symbol(code: u32) -> String {
    let mut buf = [0u8; 32];
    let n = ffi::mcp_symbol(code, &mut buf).unwrap() as usize;
    String::from_utf8(buf[..n].to_vec()).unwrap()
}
fn effect_name(e: exact_operation::EffectClass) -> String {
    match e {
        exact_operation::EffectClass::ReadOnly => symbol(0),
        exact_operation::EffectClass::Mutating => symbol(1),
    }
}
// Backing bytes for K's two circular histories. Only the public Rust
// accessor requires a borrowed VecDeque, materialized until the next write.
struct History {
    queue: [u32; 2],
    commits: bool,
    slots: Vec<Vec<u8>>,
    view: std::sync::OnceLock<VecDeque<AuditEntry>>,
}
impl History {
    fn new(commits: bool, capacity: usize) -> Self {
        Self {
            queue: [0; 2],
            commits,
            slots: vec![Vec::new(); capacity],
            view: Default::default(),
        }
    }
    fn store(&mut self, flags: u64, row: &[u8]) {
        let slot = ffi::mcp_enqueue(&mut self.queue, self.commits, flags).unwrap();
        if slot != 0 {
            self.view.take();
            self.slots[slot as usize - 1] = row.to_vec();
        }
    }
    fn borrow(&self) -> &VecDeque<AuditEntry> {
        self.view.get_or_init(|| {
            (0..self.queue[1])
                .map(|ordinal| {
                    let slot = ffi::mcp_history_index(&self.queue, self.commits, ordinal).unwrap();
                    let v: Value = decode(&self.slots[slot as usize - 1]);
                    let a = &v[2];
                    AuditEntry {
                        seq: v[0].as_u64().unwrap(),
                        delegate_id: text(&v[1]),
                        operation: text(&a[0]),
                        kind: text(&a[1]),
                        outcome: text(&a[2]),
                        committed: a[3].as_bool().unwrap(),
                        receipt: optional(&a[4]),
                        read_count: number(&a[5]),
                        changed_rows: number(&a[6]),
                        changed_fields: number(&a[7]),
                        handoff_url: optional(&a[8]),
                    }
                })
                .collect()
        })
    }
}
fn catalog(input: &str, section: u32) -> String {
    let bytes = lend(|dst| ffi::mcp_catalog(input.as_bytes(), section, dst).unwrap());
    String::from_utf8(bytes).unwrap()
}
pub struct McpSession<H> {
    st: State,
    policy: OwnedDelegationPolicy,
    host: H,
    packet: String,
    forms: BTreeMap<String, Checked>,
    log: History,
    commits: History,
}
impl<H: OperationHost> McpSession<H> {
    pub fn new(
        manifest: AgentManifest,
        policy: OwnedDelegationPolicy,
        delegate_id: impl Into<String>,
        host: H,
    ) -> Self {
        let input = format!(
            " {}",
            encode(&json!([
                policy.allowed_collections,
                delegate_id.into(),
                manifest.to_json()
            ]))
        );
        Self {
            st: state(false),
            host,
            policy,
            packet: catalog(&input, 0),
            forms: BTreeMap::new(),
            log: History::new(false, AUDIT_CAP),
            commits: History::new(true, COMMIT_AUDIT_CAP),
        }
    }
    pub fn host(&self) -> &H {
        &self.host
    }
    pub fn host_mut(&mut self) -> &mut H {
        &mut self.host
    }
    pub fn set_session_budget(&mut self, b: SessionBudget) {
        budget(&mut self.st, b)
    }
    pub fn session_budget(&self) -> SessionBudget {
        limits(&self.st)
    }
    pub fn budget_usage(&self) -> SessionBudgetUsage {
        usage(&self.st)
    }
    pub fn commit_epoch(&self) -> u64 {
        self.st[8]
    }
    pub fn audit_log(&self) -> &VecDeque<AuditEntry> {
        self.log.borrow()
    }
    pub fn commit_audit_log(&self) -> &VecDeque<AuditEntry> {
        self.commits.borrow()
    }
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        self.frame(line.as_bytes(), false)
    }
    pub fn serve_stdio<R: BufRead, W: Write>(&mut self, r: R, w: W) -> io::Result<()> {
        self.serve(r, w)
    }

    fn label(&mut self, row: Value) {
        let s = format!(" [{},{}]", encode(&row), self.packet);
        let buf = lend(|dst| ffi::mcp_label(s.as_bytes(), dst).unwrap());
        self.packet = catalog(
            &format!(" [{},{}]", std::str::from_utf8(&buf).unwrap(), self.packet),
            3,
        );
    }
    pub fn set_collection_name(&mut self, c: u16, n: impl Into<String>) {
        self.label(json!([0, c, 0, n.into()]))
    }
    pub fn set_field_name(&mut self, c: u16, f: u32, n: impl Into<String>) {
        self.label(json!([1, c, f, n.into()]))
    }
    pub fn redact_field(&mut self, c: u16, f: u32) {
        self.label(json!([2, c, f, true]))
    }
    pub fn set_context(&mut self, ctx: Option<ContextSnapshot>) -> Result<(), ContextError> {
        let v=ctx.map(|c|json!({"active_route":c.active_route,"query_params":c.query_params,"selection":c.selection})).unwrap_or_default();
        let s = format!(" [{},{}]", encode(&v), self.packet);
        let mut buf = vec![0; s.len() + 256];
        let r = ffi::mcp_context(s.as_bytes(), self.st[8], &mut buf).unwrap();
        let found = r as u32 as usize;
        match r >> 32 {
            0 => {
                self.packet = catalog(&s, 4);
                Ok(())
            }
            2 => Err(ContextError::TooManyQueryParams {
                found,
                limit: MAX_CONTEXT_QUERY_PARAMS,
            }),
            3 => Err(ContextError::TooManySelectionItems {
                found,
                limit: MAX_CONTEXT_SELECTION,
            }),
            4 => Err(ContextError::InvalidEntry(message(&buf, found))),
            5 => Err(ContextError::TooLarge {
                bytes: found,
                limit: MAX_CONTEXT_BYTES,
            }),
            6 => Err(ContextError::InvalidRoute(message(&buf, found))),
            _ => unreachable!(),
        }
    }
    fn register(&mut self, reg: Value, key: &str) -> Result<(), RegisterError> {
        let s = format!(" [{},{}]", encode(&reg), self.packet);
        let mut buf = vec![0; s.len() + 256];
        let r = ffi::mcp_register(s.as_bytes(), key == "q", &mut buf).unwrap();
        let i = r as u32 as usize;
        match r >> 32 {
            0 => {
                self.packet = catalog(
                    &format!(
                        " [{},{}]",
                        std::str::from_utf8(&buf[..i]).unwrap(),
                        self.packet
                    ),
                    if key == "q" { 2 } else { 1 },
                );
                Ok(())
            }
            1 => Err(RegisterError::EmptyName),
            2 => Err(RegisterError::DuplicateName(text(&reg["name"]))),
            3 => Err(RegisterError::ParamCountMismatch {
                expected: i,
                found: reg["params"].as_array().unwrap().len(),
            }),
            4 => Err(RegisterError::InvalidParamName(text(&reg["params"][i]))),
            5 => Err(RegisterError::DuplicateParamName(text(&reg["params"][i]))),
            6 => Err(RegisterError::InvalidHandoffRoute(message(&buf, i))),
            7 => Err(RegisterError::EmptyReadCollections),
            _ => unreachable!(),
        }
    }
    pub fn register_operation(&mut self, op: RegisteredOperation) -> Result<(), RegisterError> {
        let f = op.form.form();
        let fp = f.footprint();
        self.register(json!({"name":op.name,"description":op.description,"params":op.param_names,"types":f.params().map(ty).collect::<Vec<_>>(),
            "codes":op.refusal_codes,"route":op.handoff_route,"effect":effect_name(fp.effect),"reads":fp.read_collections(),"writes":fp.write_collections()}),"o")?;
        self.forms.insert(op.name, op.form);
        Ok(())
    }
    pub fn register_query(&mut self, q: RegisteredQuery) -> Result<(), RegisterError> {
        self.register(json!({"name":q.name,"description":q.description,"reads":q.read_collections,
            "params":q.params.iter().map(|p|&p.0).collect::<Vec<_>>(),"types":q.params.iter().map(|p|ty(p.1)).collect::<Vec<_>>()}),"q")
    }
}

impl<H: OperationHost> Driver for McpSession<H> {
    fn logs(&self) -> (Value, Value) {
        fn entry(v: Option<&AuditEntry>) -> Value {
            let Some(a) = v else { return Value::Null };
            json!({"seq":a.seq,"delegate_id":a.delegate_id,"operation":a.operation,
                "kind":a.kind,"outcome":a.outcome,"committed":a.committed,
                "receipt":a.receipt,"read_count":a.read_count,"changed_rows":a.changed_rows,
                "changed_fields":a.changed_fields,"handoff_url":a.handoff_url})
        }
        (entry(self.audit_log().back()), entry(self.commit_audit_log().back()))
    }
    fn parts(&self) -> (&State, &str) {
        (&self.st, &self.packet)
    }
    fn publish(&mut self, tag: u32, lines: &[&[u8]]) {
        let count = u32::try_from(lines.len()).expect("audit count does not fit the ABI");
        let mut committed = false;
        let mut rows = 0;
        let mut fields = 0;
        for (i, line) in lines.iter().enumerate() {
            let a: Value = decode(line);
            committed = a[3].as_bool().unwrap();
            rows = a[6].as_u64().unwrap();
            fields = a[7].as_u64().unwrap();
            let plan = audit_plan(
                self.st[11],
                u32::try_from(i).expect("index bounded by audit count"),
                self.log.queue[1],
                self.commits.queue[1],
                committed,
            );
            let cfg = format!(" {}", self.packet);
            let row = lend(|dst| ffi::mcp_entry(cfg.as_bytes(), line, plan[0], dst).unwrap());
            self.log.store(plan[1], &row);
            self.commits.store(plan[1], &row);
        }
        assert_eq!(
            ffi::mcp_publish(
                &mut self.st,
                tag,
                committed,
                rows,
                fields,
                count
            )
            .unwrap(),
            1
        )
    }
    fn effect(&mut self, op: u32, v: Value) -> Value {
        self.execute(op, v)
    }
}

fn display(f: &mut fmt::Formatter<'_>, (tag, s, a, b): (u32, &str, usize, usize)) -> fmt::Result {
    let buf = lend(|dst| ffi::mcp_display(tag, s.as_bytes(), a as u64, b as u64, dst).unwrap());
    f.write_str(std::str::from_utf8(&buf).unwrap())
}
impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        display(
            f,
            match self {
                Self::EmptyName => (1, "", 0, 0),
                Self::DuplicateName(s) => (2, s, 0, 0),
                Self::ParamCountMismatch { expected, found } => (3, "", *expected, *found),
                Self::InvalidParamName(s) => (4, s, 0, 0),
                Self::DuplicateParamName(s) => (5, s, 0, 0),
                Self::InvalidHandoffRoute(s) => (6, s, 0, 0),
                Self::EmptyReadCollections => (7, "", 0, 0),
            },
        )
    }
}
impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        display(
            f,
            match self {
                Self::InvalidRoute(s) => (8, s, 0, 0),
                Self::TooManyQueryParams { found, limit } => (9, "", *found, *limit),
                Self::TooManySelectionItems { found, limit } => (10, "", *found, *limit),
                Self::InvalidEntry(s) => (11, s, 0, 0),
                Self::TooLarge { bytes, limit } => (12, "", *bytes, *limit),
            },
        )
    }
}

fn audit_plan(seq: u64, index: u32, used: u32, commits: u32, committed: bool) -> [u64; 2] {
    let mut plan = [0u64; 2];
    if !ffi::mcp_log(seq, index, used, commits, committed, &mut plan).unwrap() {
        panic!("attempt to add with overflow");
    }
    plan
}

#[test]
#[should_panic(expected = "attempt to add with overflow")]
fn audit_sequence_overflow() {
    audit_plan(u64::MAX, 0, 0, 0, false);
}

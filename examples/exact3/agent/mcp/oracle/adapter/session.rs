fn number(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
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
fn message(buf: &[u8], n: usize) -> String {
    serde_json::from_str(&format!("\"{}\"", std::str::from_utf8(&buf[..n]).unwrap())).unwrap()
}
pub struct McpSession<H> {
    st: State,
    policy: OwnedDelegationPolicy,
    host: H,
    cfg: Value,
    packet: String,
    forms: BTreeMap<String, Checked>,
    log: VecDeque<AuditEntry>,
    commits: VecDeque<AuditEntry>,
}
impl<H: OperationHost> McpSession<H> {
    pub fn new(
        manifest: AgentManifest,
        policy: OwnedDelegationPolicy,
        delegate_id: impl Into<String>,
        host: H,
    ) -> Self {
        let cfg = json!({"m":manifest.to_json(),"o":[],"q":[],"l":[],"a":policy.allowed_collections,"d":delegate_id.into(),"c":null});
        Self {
            st: state(false),
            host,
            policy,
            packet: cfg.to_string(),
            cfg,
            forms: BTreeMap::new(),
            log: VecDeque::new(),
            commits: VecDeque::new(),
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
        &self.log
    }
    pub fn commit_audit_log(&self) -> &VecDeque<AuditEntry> {
        &self.commits
    }
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        self.frame(line.as_bytes(), false)
    }
    pub fn serve_stdio<R: BufRead, W: Write>(&mut self, r: R, w: W) -> io::Result<()> {
        self.serve(r, w)
    }

    fn label(&mut self, row: Value) {
        let s = format!(" {}", json!([row, self.cfg["l"]]));
        let buf = lend(|dst| ffi::mcp_label(s.as_bytes(), dst).unwrap());
        self.cfg["l"] = serde_json::from_slice(&buf).unwrap();
        self.packet = self.cfg.to_string();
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
        let s = format!(" {}", json!([v, self.cfg["m"]["routes"]]));
        let mut buf = vec![0; s.len() + 256];
        let r = ffi::mcp_context(s.as_bytes(), self.st[8], &mut buf).unwrap();
        let found = r as u32 as usize;
        match r >> 32 {
            0 => {
                self.cfg["c"] = v;
                self.packet = self.cfg.to_string();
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
        let s = format!(" {}", json!([reg, self.cfg[key], self.cfg["m"]["routes"]]));
        let mut buf = vec![0; s.len() + 256];
        let r = ffi::mcp_register(s.as_bytes(), key == "q", &mut buf).unwrap();
        let i = r as u32 as usize;
        match r >> 32 {
            0 => {
                self.cfg[key] = serde_json::from_slice(&buf[..i]).unwrap();
                self.packet = self.cfg.to_string();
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
        (json!(self.log.back()), json!(self.commits.back()))
    }
    fn parts(&self) -> (&State, &str) {
        (&self.st, &self.packet)
    }
    fn publish(&mut self, tag: u32, lines: &[&[u8]]) {
        let mut committed = false;
        let mut rows = 0;
        let mut fields = 0;
        for (i, line) in lines.iter().enumerate() {
            let a: Value = serde_json::from_slice(line).unwrap();
            committed = a[3].as_bool().unwrap();
            rows = a[6].as_u64().unwrap();
            fields = a[7].as_u64().unwrap();
            let mut plan = [0u64; 2];
            assert!(ffi::mcp_log(
                self.st[11],
                i as u32,
                self.log.len() as u32,
                self.commits.len() as u32,
                committed,
                &mut plan
            )
            .unwrap());
            let entry = AuditEntry {
                seq: plan[0],
                delegate_id: text(&self.cfg["d"]),
                operation: text(&a[0]),
                kind: text(&a[1]),
                outcome: text(&a[2]),
                committed,
                receipt: optional(&a[4]),
                read_count: number(&a[5]),
                changed_rows: rows as usize,
                changed_fields: fields as usize,
                handoff_url: optional(&a[8]),
            };
            if plan[1] & 1 != 0 {
                self.log.pop_front();
            }
            self.log.push_back(entry.clone());
            if plan[1] & 2 != 0 {
                if plan[1] & 4 != 0 {
                    self.commits.pop_front();
                }
                self.commits.push_back(entry);
            }
        }
        assert_eq!(
            ffi::mcp_publish(
                &mut self.st,
                tag,
                committed,
                rows,
                fields,
                lines.len() as u32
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

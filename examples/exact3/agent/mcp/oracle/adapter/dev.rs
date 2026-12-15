use super::*;
use contract::{edits::hole_info_json, CompileSession, WorkspacePolicy};
use std::path::Path;

pub struct DevPreflightSession {
    policy: WorkspacePolicy,
    compiler: CompileSession,
    st: State,
}
impl DevPreflightSession {
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::with_budget(path, SessionBudget::default())
    }
    pub fn with_budget(path: impl AsRef<Path>, b: SessionBudget) -> io::Result<Self> {
        let policy = WorkspacePolicy::new(path, MAX_SOURCE_BYTES, MAX_COMPILE_READ_BYTES)?;
        let compiler = CompileSession::with_workspace_policy(policy.clone());
        let mut st = state(true);
        budget(&mut st, b);
        Ok(Self {
            policy,
            compiler,
            st,
        })
    }
    pub fn cache_stats(&self) -> contract::CacheStats {
        self.compiler.cache_stats()
    }
    pub fn workspace_root(&self) -> &Path {
        self.policy.root()
    }
    pub fn usage(&self) -> SessionBudgetUsage {
        usage(&self.st)
    }
    pub fn tools_schema() -> Value {
        serde_json::from_slice(&lend(|dst| ffi::mcp_schema(dst).unwrap())).unwrap()
    }
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        self.frame(line.as_bytes(), false)
    }
    pub fn serve_stdio<R: BufRead, W: Write>(&mut self, r: R, w: W) -> io::Result<()> {
        self.serve(r, w)
    }
    fn completion(&mut self, op: u32, v: &Value) -> io::Result<Value> {
        let p = &self.policy;
        if op == 10 {
            return Ok(json!(p.list_contract_files(
                v[0].as_str(),
                number(&v[1]),
                number(&v[2]),
                number(&v[3])
            )?));
        }
        let path = v[0].as_str().unwrap();
        let (resolved, file, src) = if let Some(raw) = v[1].as_str() {
            let (resolved, file) = p.resolve_relative_path(path)?;
            (resolved, file, raw.to_string())
        } else {
            p.read_relative_file(path, number(&v[2]))?
        };
        let report = self.compiler.check_path_source(&resolved, &src);
        let normalize = |s: &str| {
            p.normalize_path_str(s)
                .unwrap_or_else(|| "<outside-workspace>".into())
        };
        let diags=report.diagnostics.iter().map(|d|{
            let e=&d.error;
            let path=e.file.as_ref().map(|x|normalize(&x.to_string_lossy())).unwrap_or_else(||file.clone());
            let related=e.related.iter().map(|r|json!({
                "file":r.file.as_ref().map(|x|normalize(&x.to_string_lossy())).unwrap_or_else(||path.clone()),
                "line":r.span.line,"col":r.span.col,"end_col":r.span.end_col,"note":p.scrub_message(&r.note)
            })).collect::<Vec<_>>();
            let fixes=d.fixes.iter().map(|f|{
                let mut data=f.to_json_value();
                if let Some(files)=data.pointer_mut("/action/files").and_then(Value::as_array_mut){
                    for entry in files {
                        if let Some(raw)=entry["file"].as_str(){entry["file"]=json!(normalize(raw));}
                    }
                }
                data
            }).collect::<Vec<_>>();
            json!({"file":path,"warning":e.is_warning(),"id":e.id,"line":e.span.line,"col":e.span.col,
                   "end_col":e.span.end_col,"message":p.scrub_message(&e.message),"related":related,
                   "fixes":fixes,"hole":d.hole.as_ref().map(hole_info_json)})
        }).collect::<Vec<_>>();
        Ok(json!({"file":file,"ok":report.ok,"diags":diags}))
    }
}
impl Driver for DevPreflightSession {
    fn parts(&self) -> (&State, &str) {
        (&self.st, "{}")
    }
    fn publish(&mut self, tag: u32, _: &[&[u8]]) {
        assert_eq!(
            ffi::mcp_publish(&mut self.st, tag, false, 0, 0, 0).unwrap(),
            1
        );
    }
    fn effect(&mut self, op: u32, v: Value) -> Value {
        self.completion(op,&v).unwrap_or_else(|e|json!({"err":self.policy.scrub_message(&e.to_string()),"other":e.kind()==io::ErrorKind::Other}))
    }
}

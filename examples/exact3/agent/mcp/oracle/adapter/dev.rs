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
        let mut limits = [0; 2];
        assert_eq!(ffi::mcp_workspace(0, &[], false, &mut limits).unwrap(), 1);
        let open = WorkspacePolicy::new(path, limits[0] as usize, limits[1] as usize);
        let action = ffi::mcp_workspace(1, &[], open.is_err(), &mut limits).unwrap();
        let policy = open?;
        assert_eq!(action, 2);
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
        let mut limits = [0; 2];
        let input = format!(" {v}");
        let action = ffi::mcp_workspace(op, input.as_bytes(), false, &mut limits).unwrap();
        let path = v[0].as_str();
        let read = match action {
            10 => {
                return Ok(json!(p.list_contract_files(
                    path,
                    number(&v[1]),
                    number(&v[2]),
                    number(&v[3])
                )?))
            }
            12 => p
                .resolve_relative_path(path.unwrap())
                .map(|(resolved, file)| (resolved, file, text(&v[1]))),
            13 => p.read_relative_file(path.unwrap(), number(&v[2])),
            _ => unreachable!(),
        };
        let next = ffi::mcp_workspace(action, &[], read.is_err(), &mut limits).unwrap();
        let (resolved, file, src) = read?;
        assert_eq!(next, 14);
        let report = self.compiler.check_path_source(&resolved, &src);
        let paths = |input: Value, fallback: &str, fix: bool| -> Value {
            let mut answers: Vec<Option<String>> = Vec::new();
            loop {
                let packet = format!(" {}", json!([input, fallback, answers]));
                let mut tag = 0;
                let bytes = lend(|dst| {
                    let r = ffi::mcp_paths(packet.as_bytes(), fix, dst).unwrap();
                    tag = r >> 32;
                    r as u32
                });
                let value: Value = serde_json::from_slice(&bytes).unwrap();
                if tag == 0 {
                    return value;
                }
                answers.push(p.normalize_path_str(value.as_str().unwrap()));
            }
        };
        let diags=report.diagnostics.iter().map(|d|{
            let e=&d.error;
            let path=text(&paths(json!(e.file.as_ref().map(|x|x.to_string_lossy())),&file,false));
            let related=e.related.iter().map(|r|json!({
                "file":paths(json!(r.file.as_ref().map(|x|x.to_string_lossy())),&path,false),
                "line":r.span.line,"col":r.span.col,"end_col":r.span.end_col,"note":p.scrub_message(&r.note)
            })).collect::<Vec<_>>();
            let fixes=d.fixes.iter().map(|f|paths(f.to_json_value(),&path,true)).collect::<Vec<_>>();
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

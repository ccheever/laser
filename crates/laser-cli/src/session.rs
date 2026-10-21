//! JSON-lines protocol and the in-process entry point used by the budget measurement.
//! @ref LLP 0001.003#31-the-session-protocol — request identity is independent of source and execution identity
use crate::{
    commands::Compilation,
    output::{Output, record},
    session_compile,
};
use laser_core::Json;
use laser_pilot::{
    fault::Trap,
    session::{Completion, Session, observation},
};
use laser_sema::Ty;
use std::{
    collections::{BTreeMap, VecDeque},
    io::BufRead,
};

pub struct Protocol {
    loaded: Option<Compilation>,
    runtime: Session,
    root_types: BTreeMap<String, Ty>,
    pending_types: BTreeMap<u64, (String, Ty)>,
    net_script: VecDeque<Completion>,
    execution_started: bool,
    next_node: u32,
}
impl Default for Protocol {
    fn default() -> Self {
        Self::new()
    }
}
impl Protocol {
    pub fn new() -> Self {
        Self {
            loaded: None,
            runtime: Session::new(),
            root_types: BTreeMap::new(),
            pending_types: BTreeMap::new(),
            net_script: VecDeque::new(),
            execution_started: false,
            next_node: 0,
        }
    }
    pub fn handle_line(&mut self, line: &str) -> Json {
        self.runtime.clear_trace();
        let request = match Json::parse(line) {
            Ok(request) => request,
            Err(error) => {
                return self.error(
                    Json::Null,
                    None,
                    "E_UNEXPECTED_TOKEN",
                    &format!("invalid session JSON: {error:?}"),
                );
            }
        };
        let id = request.get("id").cloned().unwrap_or(Json::Null);
        let op = request.get("op").and_then(Json::as_str);
        if request.as_object().is_none() || request.get("id").is_none() || op.is_none() {
            return self.error(
                id,
                op,
                "E_UNEXPECTED_TOKEN",
                "request requires an object with id and string op",
            );
        }
        if self.execution_started
            && matches!(op, Some("step" | "clock" | "state" | "retention"))
            && request.get("generation").is_none()
        {
            return self.error(
                id,
                op,
                "E_DOMAIN_INVALID",
                "live operation requires execution generation",
            );
        }
        if let Some(generation) = request.get("generation") {
            if generation.as_i64() != Some(self.runtime.generation() as i64) {
                return self.error(id, op, "E_DOMAIN_INVALID", "stale execution generation");
            }
        }
        let op = op.unwrap();
        match self.dispatch(op, &request) {
            Ok(mut r) => {
                self.publish_types();
                self.envelope(&mut r, id, op);
                r
            }
            Err(error) => self.error(id, Some(op), error.code, &error.message),
        }
    }
    fn publish_types(&mut self) {
        let ready = self
            .pending_types
            .keys()
            .copied()
            .filter(|task| {
                self.runtime
                    .outcome(*task)
                    .ok()
                    .is_some_and(|r| r.get("status").and_then(Json::as_str) == Some("done"))
            })
            .collect::<Vec<_>>();
        for task in ready {
            let (name, ty) = self.pending_types.remove(&task).unwrap();
            self.root_types.insert(name, ty);
        }
    }
    // LANE-STUB: replace when Pilot exposes replacement installation for its script.
    // Keep unused completions here so fakes installs a script instead of extending it.
    fn deliver_net(&mut self) -> bool {
        let pending = self
            .runtime
            .world()
            .operations
            .values()
            .any(|op| !op.retired)
            || self
                .runtime
                .retention("*")
                .ok()
                .and_then(|r| r.get("retirement_pending_ops").and_then(Json::as_i64))
                .unwrap_or(0)
                > 0;
        if pending {
            if let Some(completion) = self.net_script.pop_front() {
                self.runtime.install_net(vec![completion]);
                return true;
            }
        }
        false
    }
    fn drive_script(&mut self) -> Result<(), Trap> {
        while self.deliver_net() {
            self.runtime.drive()?;
        }
        Ok(())
    }
    fn revision(&self) -> String {
        self.loaded
            .as_ref()
            .map(|c| c.inputs.revision.clone())
            .unwrap_or_else(|| laser_core::revision_of(&[]))
    }
    fn envelope(&self, r: &mut Json, id: Json, op: &str) {
        r.set("id", id);
        r.set("op", op);
        r.set("revision", self.revision());
        r.set("generation", self.runtime.generation() as i64);
        let mut trace = self.runtime.trace();
        for event in &mut trace {
            event.set("revision", self.revision());
            if event.get("generation").is_none() {
                event.set("generation", self.runtime.generation() as i64);
            }
        }
        r.set("trace", Json::Array(trace));
    }
    fn error(&self, id: Json, op: Option<&str>, code: &str, message: &str) -> Json {
        let mut r = record("error", &self.revision());
        r.set("ok", false);
        r.set("code", code);
        r.set("message", message);
        self.envelope(&mut r, id, op.unwrap_or(""));
        r
    }
    fn dispatch(&mut self, op: &str, request: &Json) -> Result<Json, Trap> {
        let mut r = record(op, &self.revision());
        r.set("ok", true);
        match op {
            "load" => {
                let compilation = if let Some(files) = request.get("files") {
                    if request.get("paths").is_some() {
                        return Err(malformed("load accepts files or paths, not both"));
                    }
                    let mut sources = BTreeMap::new();
                    for file in files
                        .as_array()
                        .ok_or_else(|| malformed("files must be an array of {path,text}"))?
                    {
                        let path = string(file, "path")?;
                        let text = string(file, "text")?;
                        if sources.insert(path.to_string(), text.to_string()).is_some() {
                            return Err(malformed("duplicate source path"));
                        }
                    }
                    if sources.is_empty() {
                        return Err(malformed("load requires at least one source"));
                    }
                    Compilation::from_inputs(session_compile::inputs(sources), true)
                } else {
                    let paths = request
                        .get("paths")
                        .and_then(Json::as_array)
                        .ok_or_else(|| malformed("load requires files or paths"))?
                        .iter()
                        .map(|p| {
                            p.as_str()
                                .map(str::to_string)
                                .ok_or_else(|| malformed("paths must contain strings"))
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    Compilation::load(&paths, true)
                }
                .map_err(|message| malformed(&message))?;
                let ok = compilation.errors() == 0;
                r.set("ok", ok);
                r.set(
                    "diagnostics",
                    Json::Array(session_compile::diagnostics(&compilation)),
                );
                if self.loaded.is_some() {
                    self.runtime.reset();
                }
                self.root_types.clear();
                self.pending_types.clear();
                self.loaded = Some(compilation);
            }
            "trace" => {
                self.runtime.trace_on = request
                    .get("on")
                    .and_then(Json::as_bool)
                    .ok_or_else(|| malformed("trace requires boolean on"))?;
                r.set("on", self.runtime.trace_on);
            }
            "schedule" => {
                let policy = string(request, "policy")?;
                if policy != "scripted" {
                    return Err(Trap::new(
                        "E_UNSUPPORTED",
                        format!("schedule policy `{policy}`; only scripted is supported"),
                    ));
                }
                r.set("policy", "scripted");
            }
            "fakes" => {
                let mut script = Vec::new();
                let fields = request.as_object().unwrap();
                for (key, value) in fields {
                    match key.as_str() {
                        "id" | "op" | "generation" => (),
                        "net" => {
                            for completion in value
                                .as_array()
                                .ok_or_else(|| malformed("net must be a list of completions"))?
                            {
                                if let Some(error) = completion.get("error") {
                                    if completion.get("status").is_some()
                                        || completion.get("body").is_some()
                                    {
                                        return Err(malformed(
                                            "completion cannot contain both error and response",
                                        ));
                                    }
                                    script.push(Completion::Error(
                                        error
                                            .as_str()
                                            .ok_or_else(|| malformed("error must be a string"))?
                                            .to_string(),
                                    ));
                                } else {
                                    let status = integer(completion, "status")?;
                                    let body = string(completion, "body")?.as_bytes().to_vec();
                                    script.push(Completion::Response { status, body });
                                }
                            }
                        }
                        "console" if value == &Json::Null || value.as_array() == Some(&[]) => (),
                        _ => {
                            return Err(Trap::new(
                                "E_UNSUPPORTED",
                                format!("fake capability or field `{key}`"),
                            ));
                        }
                    }
                }
                self.net_script = script.into();
            }
            "eval" => {
                self.runtime.enter()?;
                let expr = string(request, "expr")?;
                let module = optional_string(request, "module")?;
                let root = optional_string(request, "as")?;
                if root.is_some_and(|name| name == "caps" || !identifier(name)) {
                    return Err(malformed("as requires an identifier other than caps"));
                }
                let loaded = self
                    .loaded
                    .as_ref()
                    .ok_or_else(|| malformed("load sources before eval"))?;
                if loaded.errors() > 0 {
                    return Err(Trap::new("E_UNSUPPORTED", "loaded sources contain errors"));
                }
                let expression = match session_compile::expression(
                    loaded,
                    expr,
                    module,
                    &self
                        .root_types
                        .iter()
                        .filter(|(name, _)| self.runtime.world().roots.contains_key(*name))
                        .map(|(n, t)| (n.clone(), t.clone()))
                        .collect(),
                    self.next_node,
                ) {
                    Ok(expression) => expression,
                    Err(diags) => {
                        r.set("ok", false);
                        r.set("diagnostics", Json::Array(diags));
                        return Ok(r);
                    }
                };
                self.next_node = expression.next_node;
                let ty = expression.ty.clone();
                self.execution_started = true;
                let task = self.runtime.evaluate(
                    expression.program,
                    expression.block,
                    &expression.bindings,
                    root.map(str::to_string),
                )?;
                self.drive_script()?;
                let outcome = self.runtime.outcome(task)?;
                r.set("task", task as i64);
                r.set("status", outcome.get("status").unwrap().clone());
                let value = outcome.get("value").unwrap().clone();
                r.set("value", value.clone());
                r.set("observation", observation(value));
                r.set("effects", Json::Array(self.runtime.effects()));
                if let (Some(root), Some(ty)) = (root, ty) {
                    if outcome.get("status").and_then(Json::as_str) == Some("done") {
                        self.root_types.insert(root.to_string(), ty);
                    } else {
                        self.pending_types.insert(task, (root.to_string(), ty));
                    }
                }
            }
            "test" => {
                let loaded = self
                    .loaded
                    .as_ref()
                    .ok_or_else(|| malformed("load sources before test"))?;
                let filter = optional_string(request, "filter")?;
                let mut isolated = Session::new();
                isolated.install_net(self.net_script.iter().cloned().collect());
                self.execution_started = true;
                let reports = crate::test_support::reports(loaded, filter, Some(&isolated));
                r.set(
                    "diagnostics",
                    Json::Array(session_compile::diagnostics(loaded)),
                );
                let ok = loaded.errors() == 0 && reports.iter().all(|r| r.status == "passed");
                let results = reports
                    .into_iter()
                    .map(|report| {
                        test_record(
                            report,
                            &loaded.inputs.revision,
                            self.runtime.generation(),
                            self.runtime.trace_on,
                        )
                    })
                    .collect();
                r.set("results", Json::Array(results));
                r.set("ok", ok);
            }
            "clock" => {
                self.runtime.clock(integer(request, "advance_ms")?)?;
                self.drive_script()?;
            }
            "step" => {
                let task = integer(request, "task")?;
                if task < 0 {
                    return Err(malformed("task must be nonnegative"));
                }
                if !self
                    .runtime
                    .world()
                    .schedule
                    .tasks
                    .contains_key(&(task as u64))
                {
                    return Err(Trap::new("E_UNSUPPORTED", "unknown task"));
                }
                self.deliver_net();
                r.set("ran", self.runtime.step(task as u64)?);
            }
            "state" => {
                r.set("observation", self.runtime.state(string(request, "path")?)?);
            }
            "retention" => {
                r.set("report", self.runtime.retention(string(request, "root")?)?);
            }
            "reset" => {
                self.runtime.reset();
                self.root_types.clear();
                self.pending_types.clear();
                r.set("restart", true);
            }
            _ => return Err(malformed(&format!("unknown session operation `{op}`"))),
        }
        Ok(r)
    }
}
pub(crate) fn test_record(
    report: laser_pilot::TestReport,
    revision: &str,
    generation: u64,
    trace: bool,
) -> Json {
    let mut r = record("test", revision);
    r.set("generation", generation as i64);
    r.set("name", report.name);
    r.set("status", report.status);
    if let Some(message) = report.message {
        r.set("message", message);
    }
    if trace {
        let events = report
            .trace
            .into_iter()
            .map(|mut event| {
                event.set("revision", revision);
                event.set("generation", generation as i64);
                event
            })
            .collect();
        r.set("trace", Json::Array(events));
    }
    r
}
fn malformed(message: &str) -> Trap {
    Trap::new("E_UNEXPECTED_TOKEN", message)
}
fn string<'a>(j: &'a Json, key: &str) -> Result<&'a str, Trap> {
    j.get(key)
        .and_then(Json::as_str)
        .ok_or_else(|| malformed(&format!("{key} must be a string")))
}
fn optional_string<'a>(j: &'a Json, key: &str) -> Result<Option<&'a str>, Trap> {
    if j.get(key).is_some() {
        string(j, key).map(Some)
    } else {
        Ok(None)
    }
}
fn integer(j: &Json, key: &str) -> Result<i64, Trap> {
    j.get(key)
        .and_then(Json::as_i64)
        .ok_or_else(|| malformed(&format!("{key} must be an integer")))
}
fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .enumerate()
            .all(|(i, c)| c == '_' || c.is_ascii_alphabetic() || i > 0 && c.is_ascii_digit())
}

pub(crate) fn serve(stdin: &mut dyn BufRead, out: &mut Output<'_>) -> Result<i32, String> {
    let mut protocol = Protocol::new();
    for line in stdin.lines() {
        let line = line.map_err(|e| format!("session input: {e}"))?;
        out.emit(protocol.handle_line(&line));
        out.flush();
        if out.failed() {
            break;
        }
    }
    Ok(0)
}

use laser_core::Json;
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

struct Pipe {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    transcript: String,
    next: i64,
    generation: i64,
}
impl Pipe {
    fn new() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_laser"))
            .args(["pilot", "--session"])
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            input: child.stdin.take(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            transcript: String::new(),
            next: 0,
            generation: 0,
        }
    }
    fn send(&mut self, request: &str) -> Json {
        let mut j = Json::parse(request).unwrap();
        j.set("id", self.next);
        self.next += 1;
        if j.get("generation").is_none() {
            j.set("generation", self.generation);
        }
        self.raw(&j.to_string_compact())
    }
    fn raw(&mut self, request: &str) -> Json {
        self.transcript.push_str(&format!("> {request}\n"));
        writeln!(self.input.as_mut().unwrap(), "{request}").unwrap();
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        self.transcript.push_str(&format!("< {line}"));
        let response =
            Json::parse(&line).unwrap_or_else(|_| panic!("invalid response: {}", self.transcript));
        assert!(
            response
                .get("revision")
                .and_then(Json::as_str)
                .unwrap()
                .starts_with("sha256:")
        );
        self.generation = response.get("generation").and_then(Json::as_i64).unwrap();
        response
    }
    fn ok(&mut self, request: &str) -> Json {
        let result = self.send(request);
        assert_eq!(
            result.get("ok"),
            Some(&Json::Bool(true)),
            "{}",
            self.transcript
        );
        result
    }
    fn eval(&mut self, expr: &str, root: &str) -> Json {
        let mut request = Json::object();
        request.set("op", "eval");
        request.set("expr", expr);
        request.set("as", root);
        self.ok(&request.to_string_compact())
    }
}
impl Drop for Pipe {
    fn drop(&mut self) {
        self.input.take();
        if std::thread::panicking() {
            eprintln!("SESSION TRANSCRIPT\n{}", self.transcript);
            let _ = self.child.kill();
        }
        let status = self.child.wait().unwrap();
        if !std::thread::panicking() {
            assert!(
                status.success(),
                "session exited with {status}: {}",
                self.transcript
            );
        }
    }
}
fn report(j: &Json) -> &Json {
    j.get("report").unwrap()
}
fn num(j: &Json, key: &str) -> i64 {
    j.get(key).and_then(Json::as_i64).unwrap()
}
fn trace(j: &Json) -> &[Json] {
    j.get("trace").and_then(Json::as_array).unwrap()
}
fn has(j: &Json, kind: &str) -> bool {
    trace(j)
        .iter()
        .any(|e| e.get("kind").and_then(Json::as_str) == Some(kind))
}
const LIFETIME: &str = r#"
using scope = Scope.new()
let net = caps.net
let task = scope.spawn(async {
  let response = await net.https_origin("https://example.com").unwrap().get("/rows")
})
let _ = await caps.clock.sleep(1)
task.close()
let _ = await caps.clock.sleep(100)
()
"#;

#[test]
fn every_operation_over_a_live_pipe_and_two_retention_points() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","paths":["examples/subscription/client.lsr","examples/subscription/tests.lsr"]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    p.ok(r#"{"op":"schedule","policy":"scripted"}"#);
    p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"first"},{"status":201,"body":"second"}],"console":null}"#);
    let fetched = p.eval(
        r#"
let first = await caps.net.https_origin("https://example.com").unwrap().get("/1")
let second = await caps.net.https_origin("https://example.com").unwrap().get("/2")
(first.unwrap().status, second.unwrap().status)
"#,
        "responses",
    );
    assert_eq!(
        fetched.get("value"),
        Some(&Json::Array(vec![200i64.into(), 201i64.into()]))
    );
    let response = p.eval(LIFETIME, "main");
    assert_eq!(
        response.get("status").and_then(Json::as_str),
        Some("pending")
    );
    let task = num(&response, "task");
    let state = p.ok(r#"{"op":"state","path":"main.scope"}"#);
    assert_eq!(
        state.get("observation").unwrap().get("truncated"),
        Some(&Json::Bool(false))
    );
    let before = p.ok(r#"{"op":"retention","root":"*"}"#);
    let step = p.ok(&format!(r#"{{"op":"step","task":{task}}}"#));
    assert_eq!(step.get("ran"), Some(&Json::Bool(false)));
    let repeat = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(report(&before), report(&repeat));
    p.ok(r#"{"op":"clock","advance_ms":1}"#);
    let pending = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(num(report(&pending), "pending_ops"), 1);
    assert_eq!(
        report(&pending).get("pending_retained"),
        Some(&Json::Array(vec!["buffer".into(), "token".into()]))
    );
    assert_eq!(num(report(&pending), "unreachable_cycles"), 0);
    p.ok(r#"{"op":"fakes","net":[{"error":"Timeout"}]}"#);
    let repeat = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(
        report(&pending),
        report(&repeat),
        "fakes must not deliver during installation"
    );
    let drained = p.ok(r#"{"op":"clock","advance_ms":100}"#);
    assert!(has(&drained, "retire"));
    let after = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(num(report(&after), "pending_ops"), 0);
    assert_eq!(num(report(&after), "reachable"), 0);
    assert_eq!(num(report(&after), "unreachable_cycles"), 0);
    let tests = p.ok(r#"{"op":"test","filter":"no matching test"}"#);
    assert_eq!(tests.get("results"), Some(&Json::Array(vec![])));
    let reset = p.ok(r#"{"op":"reset"}"#);
    assert_eq!(num(&reset, "generation"), 1);
    p.ok(r#"{"op":"trace","on":false}"#);
}

#[test]
fn reset_keeps_retirement_owners_and_rejects_old_generation() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"test.lsr","text":"test \"pass\" { assert true }"}]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    p.eval(LIFETIME, "main");
    p.ok(r#"{"op":"reset"}"#);
    let census = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(num(report(&census), "reachable"), 0);
    assert_eq!(num(report(&census), "retirement_pending_ops"), 1);
    let stale = p.send(r#"{"op":"step","task":0,"generation":0}"#);
    assert_eq!(
        stale.get("code").and_then(Json::as_str),
        Some("E_DOMAIN_INVALID")
    );
    p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"late"}]}"#);
    let clock = p.ok(r#"{"op":"clock","advance_ms":0}"#);
    assert!(has(&clock, "retire"));
    assert_eq!(
        trace(&clock)[0].get("generation").and_then(Json::as_i64),
        Some(0)
    );
    let census = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(num(report(&census), "retirement_pending_ops"), 0);
    let tests = p.ok(r#"{"op":"test","filter":"pass"}"#);
    assert_eq!(
        tests.get("results").unwrap().as_array().unwrap()[0]
            .get("status")
            .and_then(Json::as_str),
        Some("passed")
    );
}

#[test]
fn traps_fence_mutated_state_errors_recover_and_snapshots_are_bounded() {
    let mut p = Pipe::new();
    let load = p.ok(r#"{"op":"load","files":[{"path":"test.lsr","text":"object type State = { n: i53 }\nfn mutation(s: State) { s.n = 7\n assert false }"}]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    p.eval("State { n: 1 }", "state");
    let trapped = p.send(r#"{"op":"eval","expr":"mutation(state)"}"#);
    assert_eq!(
        trapped.get("code").and_then(Json::as_str),
        Some("E_ASSERT_FAILED")
    );
    let invalid = p.send(r#"{"op":"eval","expr":"40 + 2"}"#);
    assert_eq!(
        invalid.get("code").and_then(Json::as_str),
        Some("E_DOMAIN_INVALID")
    );
    assert_eq!(num(&invalid, "generation"), 0);
    let observed = p.ok(r#"{"op":"state","path":"state.n"}"#);
    assert_eq!(num(observed.get("observation").unwrap(), "value"), 7);
    p.ok(r#"{"op":"reset"}"#);
    assert_eq!(p.eval("40 + 2", "answer").get("value"), Some(&42i64.into()));
    assert_eq!(
        p.eval("answer + 1", "next").get("value"),
        Some(&43i64.into())
    );
    let large = p.eval("\"x\".repeat(5000)", "large");
    assert_eq!(
        large.get("observation").unwrap().get("truncated"),
        Some(&Json::Bool(true))
    );
    for line in [
        "not-json",
        "[]",
        "{}",
        r#"{"id":9,"op":"unknown"}"#,
        r#"{"id":10,"op":"clock","advance_ms":1.5}"#,
    ] {
        let response = p.raw(line);
        assert_eq!(response.get("kind").and_then(Json::as_str), Some("error"));
    }
    let random = p.send(r#"{"op":"schedule","policy":"random"}"#);
    assert_eq!(
        random.get("code").and_then(Json::as_str),
        Some("E_UNSUPPORTED")
    );
    let final_value = p.eval("42", "final_value");
    assert_eq!(final_value.get("revision"), load.get("revision"));
}

#[test]
fn proposed_retention_session_is_adapted_and_every_response_inspected() {
    let text = include_str!("../../../examples/subscription/retention.session.jsonl");
    let mut p = Pipe::new();
    for line in text.lines() {
        let mut request = Json::parse(line).unwrap();
        let id = num(&request, "id");
        // The proposal used path strings in files, a fakes wrapper, and implicit roots.
        request = match id {
            1 => Json::parse(r#"{"op":"load","paths":["examples/subscription/client.lsr","examples/subscription/tests.lsr"]}"#).unwrap(),
            4 => Json::parse(r#"{"op":"fakes","net":[{"status":200,"body":"seq=3\nrow=a\nrow=b\n"}]}"#).unwrap(),
            8 => Json::parse(r#"{"op":"retention","root":"*"}"#).unwrap(),
            10 => Json::parse(r#"{"op":"step","task":0}"#).unwrap(),
            11 => Json::parse(r#"{"op":"eval","expr":"1 + 2"}"#).unwrap(),
            12 => Json::parse(r#"{"op":"trace","on":false}"#).unwrap(),
            _ => request,
        };
        let response = p.send(&request.to_string_compact());
        match id {
            5 => {
                let results = response.get("results").unwrap().as_array().unwrap();
                assert_eq!(results.len(), 1);
                assert_eq!(
                    results[0].get("status").and_then(Json::as_str),
                    Some("passed")
                );
            }
            6 | 7 | 10 => assert_eq!(response.get("ok"), Some(&Json::Bool(false))),
            11 => assert_eq!(response.get("value"), Some(&3i64.into())),
            13 => assert_eq!(num(&response, "generation"), 1),
            _ => assert_eq!(response.get("ok"), Some(&Json::Bool(true))),
        }
    }
}

#[test]
fn step_delivers_only_explicit_scripted_completions_and_stops_at_suspension() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"simple.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    let start = p.eval(
        r#"
let first = await caps.net.https_origin("https://example.com").unwrap().get("/1")
let second = await caps.net.https_origin("https://example.com").unwrap().get("/2")
second.unwrap().status
"#,
        "response",
    );
    let task = num(&start, "task");
    p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"first"},{"status":204,"body":"second"}]}"#);
    let first = p.ok(&format!(r#"{{"op":"step","task":{task}}}"#));
    assert_eq!(first.get("ran"), Some(&Json::Bool(true)));
    assert!(
        trace(&first)
            .iter()
            .any(|e| e.get("action").and_then(Json::as_str) == Some("suspend"))
    );
    let pending = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert_eq!(num(report(&pending), "pending_ops"), 1);
    let second = p.ok(&format!(r#"{{"op":"step","task":{task}}}"#));
    assert!(
        trace(&second)
            .iter()
            .any(|e| e.get("action").and_then(Json::as_str) == Some("end"))
    );
    let state = p.ok(r#"{"op":"state","path":"response"}"#);
    assert_eq!(num(state.get("observation").unwrap(), "value"), 204);
}

#[test]
fn expression_checks_do_not_mutate_sources_or_reuse_dynamic_closure_nodes() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"simple.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    p.eval("|x: i53| x + 1", "callback");
    p.eval("40 + 2", "answer");
    let unavailable = p.send(r#"{"op":"eval","expr":"callback(1)"}"#);
    assert_eq!(
        unavailable.get("code").and_then(Json::as_str),
        Some("E_UNSUPPORTED")
    );
    let invalid = p.send(r#"{"op":"eval","expr":"missing()"}"#);
    assert_eq!(invalid.get("ok"), Some(&Json::Bool(false)));
    assert_eq!(
        invalid.get("diagnostics").unwrap().as_array().unwrap()[0]
            .get("kind")
            .and_then(Json::as_str),
        Some("diagnostic")
    );
    assert_eq!(
        p.eval("answer + 1", "next").get("value"),
        Some(&43i64.into())
    );
}

#[test]
fn due_timers_resume_in_deadline_order() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"simple.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    p.eval("let _ = await caps.clock.sleep(20)\n20", "later");
    p.eval("let _ = await caps.clock.sleep(10)\n10", "earlier");
    let clock = p.ok(r#"{"op":"clock","advance_ms":20}"#);
    let resumed = trace(&clock)
        .iter()
        .filter(|e| e.get("action").and_then(Json::as_str) == Some("resume"))
        .map(|e| num(e, "task"))
        .collect::<Vec<_>>();
    assert_eq!(resumed, vec![1, 0]);
    assert_eq!(
        num(
            p.ok(r#"{"op":"state","path":"earlier"}"#)
                .get("observation")
                .unwrap(),
            "value"
        ),
        10
    );
}

#[test]
fn fake_controls_install_atomically_and_are_observable_over_a_live_pipe() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"main.lsr","text":"fn main(caps: Caps) {}"}]}"#);
    p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"original"}],"random":{"seed":7},"env":{"MODE":"test"},"fs":[{"path":"nested/input","data":"seed"}]}"#);
    let first = p
        .eval("caps.random.u64()", "random")
        .get("value")
        .unwrap()
        .clone();
    assert_eq!(
        p.eval("caps.env.get(\"MODE\").unwrap()", "mode")
            .get("value"),
        Some(&"test".into())
    );
    assert_eq!(p.eval("string.from_utf8(caps.fs.read_dir(\"/nested\").unwrap().read(\"input\").unwrap()).unwrap()", "file").get("value"), Some(&"seed".into()));
    for malformed in [
        r#"{"op":"fakes","random":{"seed":8},"env":{"MODE":"wrong"},"net":[{"status":201,"body":"bad"}],"fs":[{"path":"../../escape","data":"bad"}]}"#,
        r#"{"op":"fakes","random":{"seed":9},"env":{"MODE":2},"net":[{"status":201,"body":"bad"}]}"#,
    ] {
        assert_eq!(p.send(malformed).get("ok"), Some(&false.into()));
    }
    assert_eq!(
        p.eval("caps.env.get(\"MODE\").unwrap()", "mode")
            .get("value"),
        Some(&"test".into())
    );
    assert_eq!(p.eval("let reply = await caps.net.https_origin(\"https://example.com\").unwrap().get(\"/\")\nreply.unwrap().status", "response").get("value"), Some(&200i64.into()));
    p.ok(r#"{"op":"fakes","random":{"seed":7}}"#);
    assert_eq!(
        p.eval("caps.random.u64()", "again").get("value"),
        Some(&first)
    );
    for resolution in ["Committed", "NotCommitted"] {
        p.ok(&format!(r#"{{"op":"fakes","net":[{{"lose_acknowledgement":true}},{{"resolve_as":"{resolution}"}}]}}"#));
        let expression = r#"
let client = caps.net.https_origin("https://example.com").unwrap()
let reply = await client.post("/write", b"data")
match reply {
  Err(OpError.Unknown(obligation)) => {
    let resolution = await obligation.resolve(StatusQuery.Ask)
    match resolution {
    Ok(Resolution.Committed) => "Committed",
    Ok(Resolution.NotCommitted) => "NotCommitted",
    Err(pending) => { pending.accept(Uncertainty.Accepted { reason: "test" })
 "pending" },
    }
  },
  Ok(receipt) => "unexpected",
  Err(OpError.Failed(error)) => "failed",
  Err(OpError.Cancelled) => "cancelled",
}
"#;
        assert_eq!(
            p.eval(expression, "outcome").get("value"),
            Some(&resolution.into())
        );
    }
    let retention = p.ok(r#"{"op":"retention","root":"*"}"#);
    assert!(report(&retention).get("unreachable_cycles").is_some());
}

#[test]
fn instance_trace_validates_identity_and_never_returns_the_parent_trace() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"simple.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    p.ok(r#"{"op":"trace","on":true}"#);
    p.eval("42", "answer");
    for value in ["null", "-1", "1.5", "\"child\""] {
        let result = p.send(&format!(r#"{{"op":"instance_trace","instance":{value}}}"#));
        assert_eq!(
            result.get("code").and_then(Json::as_str),
            Some("E_UNEXPECTED_TOKEN")
        );
    }
    let stale = p.send(r#"{"op":"instance_trace","instance":0,"generation":999}"#);
    assert_eq!(
        stale.get("code").and_then(Json::as_str),
        Some("E_DOMAIN_INVALID")
    );
    let result = p.ok(r#"{"op":"instance_trace","instance":0}"#);
    assert!(
        result
            .get("records")
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(trace(&result).is_empty());
    let answer = p.ok(r#"{"op":"state","path":"answer"}"#);
    assert_eq!(num(answer.get("observation").unwrap(), "value"), 42);
}

#[test]
fn step_trap_includes_a_fault_record_with_tracing_disabled() {
    let mut p = Pipe::new();
    p.ok(r#"{"op":"load","files":[{"path":"simple.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    let start = p.eval(
        r#"
let response = await caps.net.https_origin("https://example.com").unwrap().get("/1")
assert false
"#,
        "answer",
    );
    let task = num(&start, "task");
    p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"ok"}]}"#);
    let result = p.send(&format!(r#"{{"op":"step","task":{task}}}"#));
    assert_eq!(result.get("ok"), Some(&Json::Bool(false)));
    assert_eq!(result.get("kind").and_then(Json::as_str), Some("step"));
    let fault = result.get("fault").unwrap();
    assert_eq!(fault.get("kind").and_then(Json::as_str), Some("fault"));
    assert_eq!(
        fault.get("code").and_then(Json::as_str),
        Some("E_ASSERT_FAILED")
    );
    assert_eq!(num(fault, "task"), task);
    assert_eq!(
        result.get("faults").unwrap().as_array().unwrap(),
        &[fault.clone()]
    );
}

#[test]
fn step_reports_child_faults_independently_of_trace_visibility() {
    for trace_on in [false, true] {
        let mut p = Pipe::new();
        let source = r#"
fn init(caps: Caps) -> i53 { 0 }
async fn handle(inout count: i53, request: Frozen<i53>) -> Frozen<i53> {
    count += 1
    assert request.clone_payload() != 0
    Frozen.new(count)
}
async fn exercise(caps: Caps) -> i53 {
    let _ = await caps.net.https_origin("https://example.com").unwrap().get("/1")
    using worker = Instance.spawn(init, handle, caps).unwrap()
    let failed = await worker.call(Frozen.new(0))
    if failed.is_err() { 1 } else { 0 }
}
"#;
        let mut load = Json::object();
        load.set("op", "load");
        let mut file = Json::object();
        file.set("path", "child.lsr");
        file.set("text", source);
        load.set("files", Json::Array(vec![file]));
        p.ok(&load.to_string_compact());
        if trace_on {
            p.ok(r#"{"op":"trace","on":true}"#);
        }
        let start = p.eval("await exercise(caps)", "answer");
        let task = num(&start, "task");
        p.ok(r#"{"op":"fakes","net":[{"status":200,"body":"ok"}]}"#);
        let result = p.ok(&format!(r#"{{"op":"step","task":{task}}}"#));
        assert_eq!(result.get("ran"), Some(&Json::Bool(true)));
        let faults = result.get("faults").unwrap().as_array().unwrap();
        assert_eq!(faults.len(), 1, "{result:?}");
        assert_eq!(
            faults[0].get("kind").and_then(Json::as_str),
            Some("instance")
        );
        assert_eq!(
            faults[0].get("action").and_then(Json::as_str),
            Some("fault")
        );
        assert_eq!(trace(&result).is_empty(), !trace_on);
        let answer = p.ok(r#"{"op":"state","path":"answer"}"#);
        assert_eq!(num(answer.get("observation").unwrap(), "value"), 1);
        let child = p.ok(r#"{"op":"instance_trace","instance":0}"#);
        assert!(
            child
                .get("records")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r.get("code").and_then(Json::as_str) == Some("E_ASSERT_FAILED"))
        );
    }
}

#[test]
fn instance_trace_retains_faults_and_restart_incarnations_separately_from_parent() {
    let mut p = Pipe::new();
    let source = r#"
fn init(caps: Caps) -> i53 { 0 }
async fn handle(inout count: i53, request: Frozen<i53>) -> Frozen<i53> {
    count += 1
    assert request.clone_payload() != 0
    Frozen.new(count)
}
async fn exercise(caps: Caps) -> i53 {
    using worker = Instance.spawn(init, handle, caps).unwrap()
    let failed = await worker.call(Frozen.new(0))
    assert failed.is_err()
    assert worker.restart().is_ok()
    let reply = await worker.call(Frozen.new(1))
    reply.unwrap().clone_payload()
}
"#;
    let mut load = Json::object();
    load.set("op", "load");
    let mut file = Json::object();
    file.set("path", "child.lsr");
    file.set("text", source);
    load.set("files", Json::Array(vec![file]));
    p.ok(&load.to_string_compact());
    let result = p.eval("await exercise(caps)", "answer");
    assert_eq!(result.get("value"), Some(&Json::from(1i64)));
    let child = p.ok(r#"{"op":"instance_trace","instance":0}"#);
    assert_eq!(num(&child, "instance"), 0);
    let records = child.get("records").unwrap().as_array().unwrap();
    assert!(
        records
            .iter()
            .any(|e| e.get("code").and_then(Json::as_str) == Some("E_ASSERT_FAILED"))
    );
    assert!(
        records
            .iter()
            .any(|e| e.get("incarnation").and_then(Json::as_i64) == Some(1))
    );
    assert!(records.iter().all(|e| e.get("instance_domain").is_some()));
    assert!(trace(&child).is_empty());
    let again = p.ok(r#"{"op":"instance_trace","instance":0}"#);
    assert_eq!(again.get("records"), child.get("records"));
    p.eval("42", "healthy_parent");
}

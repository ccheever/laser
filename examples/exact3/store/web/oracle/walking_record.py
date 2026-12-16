"""Trace the requests and replies of the reference walk in the crate's own tests.

A copy of the unmodified crate gets trace calls in walk.rs only. Each walk
owns its trace and appends it to EXACT_WALK_TRACE when it is dropped. Walks
of stores with a seeded defect are left out, because those seeds change the
reference's own control flow. Every statement of the reference stays."""
import shutil

RECORDER = r'''
#[derive(Default)]
struct WalkTrace {
    bytes: Vec<u8>,
    seeded: bool,
}
impl Drop for WalkTrace {
    fn drop(&mut self) {
        use std::io::Write;
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let Some(path) = std::env::var_os("EXACT_WALK_TRACE") else { return };
        if self.seeded || self.bytes.is_empty() {
            return;
        }
        let mut line: String = self.bytes.iter().map(|b| format!("{b:02x}")).collect();
        line.push('\n');
        let _held = LOCK.lock();
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        f.write_all(line.as_bytes()).unwrap();
    }
}
fn walk_note(t: &mut WalkTrace, request: u8, reply: u8) {
    t.bytes.extend([request, reply]);
}
fn walk_flag(t: &mut WalkTrace, request: u8, reply: bool) -> bool {
    walk_note(t, request, u8::from(reply));
    reply
}
fn walk_stop(t: &mut WalkTrace, written: Option<Written>) -> Option<Written> {
    walk_note(t, 2, u8::from(written.is_some()));
    written
}
fn walk_keeps(t: &mut WalkTrace, keep: Option<bool>) -> Option<bool> {
    walk_note(t, 5, match keep { Some(true) => 1, Some(false) => 0, None => 2 });
    keep
}
fn walk_row(row: &Poll<Option<Merged>>) -> u8 {
    match row {
        Poll::Ready(None) => 0,
        Poll::Ready(Some(r)) if r.1.is_none() => 3,
        Poll::Ready(Some(_)) => 1,
        Poll::Pending => 2,
    }
}
fn walk_plan(step: &Option<Step>) -> u8 {
    match step {
        None => 0,
        Some(Step::Move(..)) => 1,
        Some(Step::Rewrite { .. }) => 2,
    }
}
fn walk_stop_case(total: u64, stop: u64, outputs: usize, stopped: bool) {
    use std::io::Write;
    static SEEN: std::sync::Mutex<[bool; 6]> = std::sync::Mutex::new([false; 6]);
    let Some(path) = std::env::var_os("EXACT_WALK_STOPS") else { return };
    let class = 2 * (total.cmp(&stop) as i8 + 1) as usize + usize::from(outputs != 0);
    let mut seen = SEEN.lock().unwrap();
    if seen[class] {
        return;
    }
    seen[class] = true;
    let line = format!("{total} {stop} {outputs} {}\n", u8::from(stopped));
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(line.as_bytes()).unwrap();
}
fn walk_yield<T>(t: &mut WalkTrace) -> Result<Option<T>, Refusal> {
    walk_note(t, 0, 0);
    Ok(None)
}
'''


def record_walk(path):
    text = path.read_text()
    start = text.index("    fn walk_on<")
    end = text.index("    fn merge_window(", start)
    body = text[start:end]

    def sub(old, new, count):
        nonlocal body
        assert body.count(old) == count, (old, body.count(old))
        body = body.replace(old, new)

    drain = "self.drain(files, inputs, cutter, writer, out)?"
    sub("if !" + drain + " {", "if !walk_flag(trace, 1, " + drain + ") {", 3)
    sub("            " + drain + ";\n            if let Some(written)",
        "            let drained = " + drain + ";\n            walk_note(trace, 14, u8::from(drained));\n            if let Some(written)", 1)
    sub("stopped(walk.stop, out, writer, cutter, changes)",
        "walk_stop(trace, stopped(walk.stop, out, writer, cutter, changes))", 3)
    sub("if self.paused() {", "if walk_flag(trace, 3, self.paused()) {", 3)
    sub("return Ok(None)", "return walk_yield(trace)", 8)
    sub("                        match row {",
        "                        walk_note(trace, 4, walk_row(&row));\n                        match row {", 1)
    sub("match self.keeps_delete(files, older, key)? {",
        "match walk_keeps(trace, self.keeps_delete(files, older, key)?) {", 1)
    sub("                                pending.take();",
        "                                walk_note(trace, 10, 0);\n                                pending.take();", 1)
    sub("let ((key, value, hash, form), _) = pending.take().unwrap();",
        "walk_note(trace, 6, 0);\n                    let ((key, value, hash, form), _) = pending.take().unwrap();", 1)
    sub("*merge = None;", "walk_note(trace, 11, 0);\n                *merge = None;", 1)
    sub("let Some(step) = plan.next(remain) else {",
        "let step = plan.next(remain);\n                walk_note(trace, 7, walk_plan(&step));\n                let Some(step) = step else {", 1)
    sub("cutter.moved(input, index, &inputs[input][index]);",
        "walk_note(trace, 8, 0);\n                        cutter.moved(input, index, &inputs[input][index]);", 1)
    sub("*merge = Some(component);", "walk_note(trace, 9, 0);\n                        *merge = Some(component);", 1)
    sub("        cutter.finish();\n", "        walk_note(trace, 12, 0);\n        cutter.finish();\n", 1)
    sub("        Ok(Some(Written {", "        walk_note(trace, 13, 0);\n        Ok(Some(Written {", 1)
    sub("            finishing,\n            ..\n        } = w;\n",
        "            finishing,\n            trace,\n            ..\n        } = w;\n"
        "        #[cfg(any(test, feature = \"observe\"))]\n"
        "        if self.seed != super::Seed::None {\n            trace.seeded = true;\n        }\n"
        "        trace.bytes.push(254);\n", 1)
    text = text[:start] + body + text[end:]
    case = "    let last = writer.output.last().filter(|_| done);\n"
    assert text.count(case) == 1
    text = text.replace(case, case + "    walk_stop_case(out.total(), stop, writer.output.len(), last.is_some());\n")
    call = "        let walked = self.walk_on(files, inputs, older, rows, out, w, &mut plan, &mut cutter);\n"
    assert text.count(call) == 1
    text = text.replace(call, call + "        if walked.is_err() {\n            w.trace.bytes.push(253);\n        }\n")
    for old, new in [("    finishing: bool,\n}\n", "    finishing: bool,\n    trace: WalkTrace,\n}\n"),
                     ("            finishing: false,\n        }\n", "            finishing: false,\n            trace: WalkTrace::default(),\n        }\n")]:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    path.write_text(text + RECORDER)


def traced_tree(lane, work):
    """A copy of the reference workspace whose walk records its traces."""
    tree = work / "traced"
    if not (tree / "Cargo.lock").exists():
        shutil.copytree(lane / "rust", tree, symlinks=True, dirs_exist_ok=True)
    shutil.copytree(lane / "rust/store/web/src", tree / "store/web/src", dirs_exist_ok=True)
    record_walk(tree / "store/web/src/native/runs/walk.rs")
    return tree


def stop_vectors(cases):
    """The stop decision at each relation of appended bytes to the stop."""
    rows = sorted({tuple(map(int, line.split())) for line in cases.splitlines() if line})
    out = []
    for i, (total, stop, outputs, stopped) in enumerate(rows):
        out.append(f"@export_abi\npub fn test_sw_walkstop_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                   f"\treturn sw_walking_stopped(total: {total}, stop: {stop}, outputs: {outputs})=={'true' if stopped else 'false'}\n")
    return "".join(out)


def walk_vectors(traces, limit=1000, longest=16000):
    """One K case per distinct walk, in a fixed order."""
    walks = sorted({t for t in traces.split() if t}, key=lambda t: (len(t), t))
    walks = [bytes.fromhex(t) for t in walks if len(t) // 2 <= longest]
    if len(walks) > limit:
        step = len(walks) / limit
        walks = [walks[int(i * step)] for i in range(limit)]
    out = []
    for i, walk in enumerate(walks):
        literal = "".join(f"\\x{b:02x}" for b in walk)
        out.append(f"@export_abi\npub fn test_sw_walkturn_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                   f"\treturn sw_test_walking(trace: b\"{literal}\", calls: {walk.count(254)})\n")
    return "".join(out)

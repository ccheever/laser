"""Run Rust harness decisions against scripted platform completions."""
import json
import os
from pathlib import Path
import shutil
import subprocess

import check
import replay
import targets

base = Path("controls/oracle")
work = check.work


def reference(name, original, compare=False, samples=1000000):
    tests = check.tree / "apple/tool/tests"
    source = (tests / (original + ".rs")).read_text()
    if name == "s2":
        command = "use std::process::Command;"
        if source.count(command) != 1:
            raise ValueError("missing command seam")
        source = source.replace(command, "use Script as Command;")
    target = tests / ("controls_" + name + ".rs")
    helper = (base / (name + ".rs")).read_text()
    if name == "gesture":
        for old, new in [("use exact_apple_tool::{", "use platform::{"),
                         ("use std::{fs, time::Instant};", "use platform::fs; use std::time::Instant;")]:
            if source.count(old) != 1:
                raise ValueError("missing gesture host import")
            source = source.replace(old, new)
        target.write_text(helper + "\n" + source)
    else:
        target.write_text(source + "\n" + helper)
    cmd = ["cargo", "rustc", "--offline", "--locked", "-p", "exact-apple-tool",
           "--test", target.stem, "--message-format=json", "--", "-C", "opt-level=3"]
    if compare:
        cmd.extend(["--cfg", "compare", "-L", f"native={work}", "-l", f"static={name}"])
    try:
        p = subprocess.run(cmd, cwd=check.tree, capture_output=True, text=True)
        data = [json.loads(line) for line in p.stdout.splitlines()]
        log = work / (name + "-build.log")
        log.write_text(p.stderr + "\n".join(r["message"]["rendered"] for r in data
                                          if r["reason"] == "compiler-message"))
        if p.returncode:
            raise RuntimeError(log.read_text()[-3000:])
        binary, = [r["executable"] for r in data if r.get("executable") and r["target"]["name"] == target.stem]
        for test in (["capture_controls", "compare_controls"] if compare else ["capture_controls"]):
            result = check.run([binary, "--exact", test], cwd=check.tree,
                               env=dict(os.environ, SAMPLES=str(samples)), log=name + "-" + test + ".log")
            if "1 passed" not in result:
                raise ValueError(result)
        info = dict(command=" ".join(cmd).replace(str(work), "$AT_WORK"), test="--exact capture_controls")
        if compare:
            counts = json.loads((work / (name + "-counts.json")).read_text())
            if name == "gesture":
                info["invalid_utf8"] = counts.pop()
                if info["invalid_utf8"] != (samples+9)//10:
                    raise ValueError(info)
            if sum(counts) != samples:
                raise ValueError(counts)
            info.update(generated=counts, samples=samples, comparison="--exact compare_controls")
        print(name, info, flush=True)
        return info
    finally:
        target.unlink()


def prepare(name):
    for p in Path("vendor/base").glob("*.lsrk"):
        shutil.copyfile(p, work / p.name)
    if name == "gesture":
        shutil.copyfile("types.lsrk", work / "types.lsrk")
    src = (base / (name + ".lsrk")).read_text()
    if name == "s2":
        # Keep the device group's private decoder and stable key order unchanged.
        reader = Path("devices/values.lsrk").read_text().split("fn at_devices_result")[0]
        cmp = Path("devices/candidates.lsrk").read_text()
        keys = Path("devices/lease_json.lsrk").read_text()
        imports, body = src.split("\n\n", 1)
        src = (imports + "\n" + reader + cmp[cmp.index("fn at_devices_cmp"):cmp.index("fn at_devices_before")]
               + keys[keys.index("fn at_devices_keys"):keys.index("fn at_devices_atom")] + body)
    (work / (name + ".lsrk")).write_text(src)
    return src


def archive(name):
    prepare(name)
    return check.compile_k(name + ".lsrk", "--static-lib", "lib" + name + ".a", "--emit-abi", name + "_abi")


def lit(s):
    return replay.literal(s.encode())


def s2_tests(rows):
    inputs, files, cases = rows
    names = ["Field", "FieldEvents", "TextArea", "InsetTextField", "GrowingTextArea", "Harness"]
    args = ", ".join(k + ": " + lit(inputs[n]) for k, n in zip(
        ["field", "events", "area", "insets", "growing", "harness"], names))
    tests = [f"""
fn at_controls_fixture(file: u32, edit dst: Arena[u8]) -> bool:
    facets fuel
    return at_controls_s2_file(file:, {args}, edit dst:)
"""]
    for i, f in enumerate(["Field", "TextArea", "Harness", "Unobserved", "FieldSeedIme", "TextAreaSeedRo"]):
        expected = files[f + ".swift"]
        tests.append(f"""
pub fn test_at_s2_file_{i}() -> bool:
    facets fuel
    var dst: Arena[u8]=arena_new(0)
    if not at_controls_fixture(file: {i}, edit dst:): return false
    return dst.len=={len(expected.encode())} and dst.as_slice().eq_at(0,{lit(expected)})
""")
    # Intern repeated trace events, preserving calls, arguments and order.
    steps = {}
    for i, (events, ok) in enumerate(cases):
        calls = []
        prev = ""
        for args, code, out, err in events:
            arg = "\0".join(args)
            sdk = prev if args[0] == "swiftc" else ""
            key = (arg, code, out, err, sdk)
            idx = steps.setdefault(key, len(steps))
            calls.append(f"    if not at_controls_step_{idx}(edit job:, edit id: id.as_mut_slice()): return false")
            prev = out
        tests.append(f"""
pub fn test_at_s2_trace_{i}() -> bool:
    facets fuel
    var job=AtControlsS2(stage: 0, owned: false, failed: false, length: 0)
    var id: FixedArray[u8, 256]=fixed_new()
""" + "\n".join(calls) + f"""
    return job.stage==19 and job.failed=={str(not ok).lower()}
""")
    for (arg, code, out, err, sdk), i in steps.items():
        tests.append(f"""
fn at_controls_step_{i}(edit job: AtControlsS2, edit id: Slice[u8]) -> bool:
    facets fuel
    var buf: Arena[u8]=arena_new(0)
    if not at_controls_request(job:, arm: true, sdk: {lit(sdk)}, dir: b"/tmp dir", id:, edit buf:): return false
    if buf.len!={len(arg.encode())} or not buf.as_slice().eq_at(0,{lit(arg)}): return false
    return at_controls_complete(edit job:, code: {code}, stdout: {lit(out)}, stderr: {lit(err)}, edit id:)
""")
    return "\n".join(tests).replace("    ", "\t")


def survey(name, src, tests, faults):
    import compiler_guard
    import csv
    from hashlib import sha256
    import tempfile

    digest = sha256((src + tests + repr(faults)).encode())
    for path in [base / "trial.py", Path("oracle/wasm.js"), *sorted(Path("vendor/base").glob("*.lsrk"))]:
        digest.update(path.read_bytes())
    if name == "gesture":
        digest.update(Path("types.lsrk").read_bytes())
    signature = dict(**compiler_guard.identity(), inputs=digest.hexdigest())
    cache = base / (name + "_survey.json")
    if cache.exists():
        prior = json.loads(cache.read_text())
        if prior["signature"] == signature:
            return prior
    import shlex
    command = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B trial.py ' + name
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root = Path(tmp)
        file = name + ".lsrk"
        original = (base / file).read_text()
        imports, body = original.split("\n\n", 1)
        start = len(imports) + 1
        assert src.startswith(imports + "\n") and src.endswith(body)
        (root / "dependencies.txt").write_text(src[start:-len(body)])
        (root / "assertions.txt").write_text(tests.replace("pub fn test_", "@export_abi\npub fn test_"))
        for path in [base / file, base / "trial.py", Path("oracle/wasm.js"), *Path("vendor/base").glob("*.lsrk")]:
            shutil.copyfile(path, root / path.name)
        if name == "gesture":
            shutil.copyfile("types.lsrk", root / "types.lsrk")
        for path in [base / "native_trial.py", Path("oracle/native_report.py")]:
            shutil.copyfile(path, root / path.name)
        trial = ["python3", "-B", "trial.py", name]
        check.run(trial, cwd=root, log=name + "-trial.log")
        directed = []
        for key, (old, new) in faults.items():
            if old not in original:
                raise ValueError(key)
            (root / file).write_text(original.replace(old, new, 1))
            fault = subprocess.run(trial, cwd=root, capture_output=True, text=True)
            if not fault.returncode or "Error: laser_test_at_" not in fault.stderr:
                raise RuntimeError(key + fault.stderr[-1000:])
            directed.append(key)
        (root / file).write_text(original)
        for product in ["trial.lsrk", "trial.wasm"]:
            (root / product).unlink(missing_ok=True)
        out = work / (name + "-sweep.tsv")
        args = ["kmutate", file, "--root", ".", "--jobs", "1", "--timeout", "120",
                "--max", "8", "--seed", "1", "--out", str(out),
                "--fast", command, "--run", command.replace("trial.py", "native_trial.py")]
        p = subprocess.run(args, cwd=root)
        if p.returncode not in (0, 1):
            raise RuntimeError(file)
        rows = list(csv.DictReader(out.read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
        if len(rows) != 8 or any(r["result"] != "refused" for r in rows):
            raise ValueError([r for r in rows if r["result"] != "refused"])
    report = dict(signature=signature, directed=directed, command=shlex.join(args).replace(str(work), "$AT_WORK"),
                  sample=rows)
    cache.write_text(json.dumps(report, indent=2) + "\n")
    return report

s2_faults = {
    "availability": ("tag!=8", "tag==8"),
    "runtime": ('part: b"iOS"', 'part: b"macOS"'),
    "seed": ('b"if false {"', 'b"if true {"'),
    "flags": ("CANVAS_FIELD_EVENTS", "NO_EVENTS"),
    "boot": ("current state: Booted", "current state: Unknown"),
    "release": ("else if job.owned:", "else if not job.owned:"),
    "probe": ("S2_TEXTAREA_SIM_PASSED", "S2_TEXTAREA_SIM_FAILED"),
    "readonly": ("isEditable = false", "isEditable = true"),
}


def pack(data):
    # Deduplicate xcrun events shared by fault cases without dropping order.
    inputs, files, rows = data
    events = {}
    indices = []
    for steps, ok in rows:
        indices.append([[events.setdefault(json.dumps(s, ensure_ascii=False), len(events))
                         for s in steps], ok])
    return dict(inputs=inputs, files=files, events=list(map(json.loads, events)), traces=indices)


def compile_five(files, first):
    import platforms
    import tempfile

    sdk = platforms.run(["xcrun", "--sdk", "iphonesimulator", "--show-sdk-path"]).strip()
    commands = []
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        for name, contents in files.items():
            (Path(tmp) / name).write_bytes(contents.encode())
        for args, _, _, _ in first:
            if args[0] != "swiftc":
                continue
            paths = [a.replace("/tmp dir/", tmp + "/") if a != "/Test SDK" else sdk for a in args]
            platforms.run(["xcrun", *paths], log=f"s2-compile-{len(commands)}.log")
            commands.append(["xcrun", *args])
    if len(commands) != 5:
        raise ValueError(commands)
    return commands


def textarea(both, full, target=None):
    name = "s2"
    src = prepare(name)
    record = json.loads((base / "s2.json").read_text())
    rows = [[[record["events"][i] for i in indices], ok] for indices, ok in record["traces"]]
    tests = s2_tests((record["inputs"], record["files"], rows)) + (base / "s2_bounds.lsrk").read_text()
    result = both("s2_replay", src, tests, tests.count("pub fn test_at_"))
    if not full:
        return result
    result["build"] = archive(name)
    result.update(traces=len(rows), accepted=sum(ok for _, ok in rows),
                  files=len(record["files"]), simulated=True, device_executed=False)
    suite = targets.mac_suite("s2_textarea", target)
    if "skipped" in suite:
        result["oracle"] = suite
        result["swiftc"] = dict(skipped="iOS Simulator SDK requires macOS")
    else:
        result["oracle"] = dict(**suite, **reference(name, "s2_textarea", True))
        if pack(json.loads((work / "s2.json").read_text())) != record:
            raise ValueError("Rust S2 traces or sources changed")
        result["generated_text"] = result["oracle"]["samples"]
        result["swiftc"] = compile_five(record["files"], rows[0][0])
    result["survey"] = survey(name, src, tests, s2_faults)
    return result

def gesture_tests(record):
    photo = bytes(record["photo"])
    # The provider gives each successful build a distinct bundle path.
    spans = [b"/bundle/5", b"/bundle/6", b"/bundle/10", b"/bundle/12", "sim λ".encode()]
    values = b"".join(spans)
    paths = [f"    spans[{i}]=AtSpan(start: {sum(map(len, spans[:i]))}, length: {len(x)})"
             for i, x in enumerate(spans)]
    tests = [f"""
fn at_controls_short(job: AtControlsGesture, edit products: Slice[AtProduct], spans: Slice[AtSpan], photo: Slice[u8], limit: u32) -> bool:
    facets fuel
    var tiny: Arena[u8]=arena_new(0)
    return not at_controls_gesture_request(job:, edit products:, root: b"/test repo", photo:, bytes: {replay.literal(values)}, spans:, pid: 419, limit:, edit buf: tiny)

fn at_controls_event(edit job: AtControlsGesture, edit products: Slice[AtProduct], edit lines: Arena[u8], reply, code: u32, probe: bool, request, output: Slice[u8]) -> bool:
    facets fuel
    var buf: Arena[u8]=arena_new(0)
    var spans: FixedArray[AtSpan,5]=fixed_new()
""" + "\n".join(paths) + f"""
    let photo={replay.literal(photo)}
    if probe:
        for limit in 0..<request.len:
            if not at_controls_short(job:, edit products:, spans: spans.as_slice(), photo:, limit:): return false
    if not at_controls_gesture_request(job:, edit products:, root: b"/test repo", photo:, bytes: {replay.literal(values)}, spans: spans.as_slice(), pid: 419, limit: request.len, edit buf:): return false
    if buf.len!=request.len or not buf.as_slice().eq_at(0,request): return false
    let product=AtProduct(bundle: reply, executable: 0, identifier: 0, executable_bytes: 0, bundle_bytes: 0, ledger: 0)
    let device=AtSimulator(id: 4, owns_device: 1, pids: 0, bundles: 0, name: 0, pin: 0)
    return at_controls_gesture_finish(edit job:, edit products:, product:, device:, code:, photo:, output:, edit lines:)
"""]
    for i, (steps, status, lines, mismatch) in enumerate(record["traces"]):
        calls = []
        for j, (op, args, code) in enumerate(steps):
            request = "\0".join([op, *args]).encode()
            reply = 0xffffffff
            output = b""
            if op in ("core", "build"):
                reply = spans.index(f"/bundle/{j+1}".encode())
            if op == "write":
                request += b"\0" + photo
            if op == "read":
                output = bytes([photo[0] ^ mismatch]) + photo[1:]
            if op == "xcodebuild":
                output = record["report"].encode()
            calls.append("    if not at_controls_event(edit job:, edit products: products.as_mut_slice(), edit lines:, "
                         f"reply: {reply}, code: {code}, probe: {str(i==0).lower()}, request: {replay.literal(request)}, "
                         f"output: {replay.literal(output)}): return false")
        tests.append(f"""
pub fn test_at_gesture_{i}() -> bool:
    facets fuel
    var job=AtControlsGesture(stage: 0, error: 0, device: 0xffffffff, count: 0)
    var products: FixedArray[AtProduct,4]=fixed_new()
    var lines: Arena[u8]=arena_new(0)
""" + "\n".join(calls) + f"""
    if job.stage!=20 or job.error!={status}: return false
    return lines.len=={len(lines.encode())} and lines.as_slice().eq_at(0,{lit(lines)})
""")
    return "\n".join(tests).replace("    ", "\t")


gesture_faults = {
    "short_0": ("if not at_controls_byte(limit:, edit buf:, value: 48+opt.development) or not at_controls_byte(limit:, edit buf:, value: 0): return false",
                "if not at_controls_byte(limit:, edit buf:, value: 48+opt.development) or not at_controls_byte(limit:, edit buf:, value: 0): return true"),
    "short_1": ("if not at_controls_byte(limit:, edit buf:, value: 0) or not at_controls_scratch(limit:, edit buf:, root:, pid:): return false",
                "if not at_controls_byte(limit:, edit buf:, value: 0) or not at_controls_scratch(limit:, edit buf:, root:, pid:): return true"),
    "short_2": ("if not at_controls_put(limit:, edit buf:, s: b\"/Observe.xcodeproj\\x00-scheme\\x00Observe\\x00-derivedDataPath\\x00\") or not at_controls_scratch(limit:, edit buf:, root:, pid:): return false",
                "if not at_controls_put(limit:, edit buf:, s: b\"/Observe.xcodeproj\\x00-scheme\\x00Observe\\x00-derivedDataPath\\x00\") or not at_controls_scratch(limit:, edit buf:, root:, pid:): return true"),
    "project": ("Observe.xcscheme", "Other.xcscheme"),
    "development": ("opt.development=1", "opt.development=0"),
    "asset": ("not output.eq_at(0,photo)", "false"),
    "install": ("products[n-13]", "products[0]"),
    "parallel": ("-parallel-testing-enabled", "-parallel-testing-disabled"),
    "filter": ('b"Executed "', 'b"Executed"'),
    "precedence": ("if job.error==0", "if job.error!=0"),
    "cleanup": ("else if n<18: job.stage=18", "else if n<18: job.stage=20"),
}


def gestures(both, full):
    name = "gesture"
    src = prepare(name)
    record = json.loads((base / "gesture.json").read_text())
    tests = gesture_tests(record) + (base / "gesture_bounds.lsrk").read_text()
    result = both("gesture_replay", src, tests, tests.count("pub fn test_at_"))
    if not full:
        return result
    result["build"] = archive(name)
    result["oracle"] = reference(name, "gestures", True)
    if json.loads((work / "gesture.json").read_text()) != record:
        raise ValueError("Rust gesture traces changed")
    result.update(traces=len(record["traces"]), photo_bytes=len(record["photo"]),
                  simulated=True, device_executed=False)
    result["survey"] = survey(name, src, tests, gesture_faults)
    return result

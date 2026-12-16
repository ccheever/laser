"""Detect calling K and then ignoring its answer, even on a correct fallback."""
import json
from pathlib import Path
import re
import shutil

import check
from adapter import bypass, overlay
import replay


def wrong_library(source):
    # Keep return types, UTF-8 and lengths intact. Removing Pan also changes
    # the single-handler plan. The header is the only build-time entry.
    for old, new in [("event==34", "event==33"), ("func makePolicyPan", "func fakePolicyPan"),
                     ("GrowingTextArea", "MissingTextArea"), ("datePickerType", "fakePickerType"),
                     ("(*ExactGestureCommitEmit)", "(*WrongGestureCommitEmit)")]:
        if source.count(old) != 1:
            raise ValueError(old)
        source = source.replace(old, new, 1)
    (check.work / "wrong.lsrk").write_text(source)
    return check.compile_k("wrong.lsrk", "--static-lib", "libwrong.a")


def originals():
    rows = replay.inputs()
    def text(kind, flags):
        return next(r["bytes"] for r in rows if r.get("writer") == kind and r.get("flags", []) == flags)
    return dict(emit_pan=text("pan", [True]), emit_textarea_type=text("editor", [True]),
                emit_control_hooks=text("control", [False, False, False, True]),
                is_gesture_commit=next(r["commit"] for r in rows if r.get("event") == 34),
                plan_uses_gesture_commits=next(r["commit"] for r in rows if r.get("case") == "pan"),
                gesture_bridge_c_header=text("header", []))


def inject(source, name, value):
    signature = "main" if name == bypass.header else name
    start = source.index("{", source.index("fn " + signature + "(")) + 1
    indent = "    " if name in ("emit_textarea_type", "emit_control_hooks") else ""
    end = source.index("\n" + indent + "}", start)
    body = source[start:end]
    answer = json.dumps(value)
    seed = f'if std::env::var("FALLBACK").as_deref() == Ok("{name}")'
    if name == bypass.header:
        body = body.replace('print!("{header}");', seed + ' { header = ' + answer + '.to_string(); }\n    print!("{header}");')
    elif isinstance(value, bool):
        body = "let result = {" + body + "};\n" + seed + " { " + answer + " } else { result }"
    else:
        body += ";\n" + seed + " { out.clear(); out.push_str(" + answer + "); }"
    return source[:start] + body + source[end:]


def verify(source):
    build = wrong_library(source)
    truth = originals()
    bindings = (check.work / "abi/apple_tool.rs").read_text()
    entries = set(re.findall(r"pub fn laser_at_(\w+)\(", bindings))
    if entries != set(truth) or entries != set(bypass.runtime) | {bypass.header}:
        raise ValueError("uncovered adapter entry")
    examples = overlay.tool / "examples"
    # Compiled only in the probe, never in the library or its test binaries.
    (check.work / "gesture.h").write_text(truth[bypass.header])
    shutil.copyfile(overlay.base / "bridge.rs", examples / "bridge.in")
    for file, target in [("control_hooks", "control.in"), ("gesture_hooks", "gesture.in"), ("header", "header.in")]:
        code = (overlay.base / (file + ".rs")).read_text().replace('"bridge.rs"', '"bridge.in"')
        for name, value in truth.items():
            if "fn " + name + "(" in code or (file == "header" and name == bypass.header):
                code = inject(code, name, value)
        (examples / target).write_text(code)
    args = ["rustc", "--edition=2021", "header.in", "--crate-name", "header", "-L", "native=" + str(check.work),
            "-l", "static=wrong", "-o", str(check.work / "wrong_header")]
    check.run(args, cwd=examples)
    example = examples / "at_answers.rs"
    shutil.copyfile("controls/oracle/adapter/answers.rs", example)
    cmd = ["cargo", "rustc", "--offline", "--locked", "-p", "exact-apple-tool",
           "--example", "at_answers", "--message-format=json", "--", "-L", "native=" + str(check.work),
           "-l", "static=wrong"]
    log = check.run(cmd, cwd=overlay.tree, log="answers-build.log")
    messages = [json.loads(line) for line in log.splitlines() if line.startswith("{")]
    binary, = [r["executable"] for r in messages if r.get("executable")
               and r["target"]["name"] == "at_answers"]

    def observe(name):
        env = dict(overlay.isolated(), FALLBACK=name)
        values = json.loads(check.run([binary], cwd=overlay.tree, env=env))
        values[bypass.header] = check.run([check.work / "wrong_header"], env=env)
        return values

    changed = observe("")
    if any(changed[k] == v for k, v in truth.items()):
        raise ValueError("adapter discarded a K result")
    for name in sorted(entries):
        if observe(name) != dict(changed, **{name: truth[name]}):
            raise ValueError("undetected call-then-fallback at " + name)
    example.unlink()
    for file in ("bridge.in", "gesture.in", "control.in", "header.in"):
        (examples / file).unlink()
    return dict(build=build, refused=sorted(entries), command=" ".join(cmd).replace(str(check.work), "$AT_WORK"))

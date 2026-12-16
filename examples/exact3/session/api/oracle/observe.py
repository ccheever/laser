"""Instrument a scratch copy of the ABI wrappers, never the Rust tests."""
import os
from pathlib import Path
import re
import shutil
import subprocess

# The successful binding is the only thing changed. Each challenge has a
# separate process and a precise public answer, including the Option tag.
CHALLENGES = {
    "api_fields": ("sa_struct", {
        "api_key": ("if event==1 && out_ret==2 {fields.seen &= !2; out_ret=0;}", "missing"),
    }),
    "record_order": ("sa_struct", {
        "record_fields": ("if event==0 && (1..=2).contains(&out_ret) {out_ret=3-out_ret;}", '{"presented":2,"engine":1}'),
    }),
    "visit_order": ("sa_visit", {
        "reorder": ("if event==0 && (1..=2).contains(&out_ret) {out_ret=3-out_ret;}", '{"text":"OK","result":1,"findings":[]}'),
    }),
    "visit_names": ("sa_visit", {
        "unknown": ("if event==1 && out_ret==2 {fields.seen &= !2; out_ret=0;}", "missing"),
    }),
    "routing": ("sa_plan", {
        "reroute": ("plan.kind=49;", '{"unsaved":1,"refused":2,"unconfirmed":3,"within_ms":4}'),
    }),
    "zero": ("sa_is_zero", {
        "omit": ("out_ret=false;", '{"unsaved":1,"refused":2,"unconfirmed":3,"within_ms":4,"unstored_replies":0}'),
    }),
    "read_status": ("sa_receive", {"empty": ("out_ret=0;", "None")}),
    "fill": ("sa_fill", {"fill_digit": ("if !dst.is_empty() {dst[0]=b'7';}", "Some(7)")}),
    "write_status": ("sa_write", {"finish": ("out_ret=2<<32;", "false")}),
    "limit": ("sa_problem", {"short": ("out_ret=4;", "Host")}),
    "display": ("sa_format", {
        "display_text": ("dst[6] = b'D';", "press Demo"),
    }),
    "citation": ("sa_cite", {
        "turn": ("dst[8] = b'7';", "7 point"),
    }),
    "checkpoint": ("sa_checkpoint", {
        "digit": ("dst[0] = b'7';", "72.000000000000dead"),
        "length": ("out_ret -= 1;", "12.000000000000dea"),
    }),
    "parse_checkpoint": ("sa_parse", {
        "turns": ("pair[0] = 77;", "Some((77, 57005))"),
        "digest": ("pair[1] = 33;", "Some((12, 33))"),
        "reject": ("out_ret = false;", "None"),
    }),
    "parse_reject": ("sa_parse", {
        "accept": ("pair.copy_from_slice(&[21, 34]); out_ret = true;", "Some((21, 34))"),
    }),
    "refused": ("sa_refused", {
        "code": ("out_ret = 7;", "Busy failure 1"),
        "message": ("dst[8] = b'7';", "EditRefused failure 7"),
    }),
}


def result_observer(name):
    code = ""
    for binding, changes in CHALLENGES.values():
        if name != binding:
            continue
        for key, (edit, _) in changes.items():
            code += f'''
    if st == 0 && std::env::var("SESSION_RESULT").as_deref() == Ok("{key}") {{
        {edit}
        std::fs::write(std::env::var_os("SESSION_CHANGED").unwrap(), "{name}").unwrap();
    }}'''
    return code


def result_checks(exe, label, work, baseline, section):
    name, changes = CHALLENGES[label]
    verified = []
    for key, (_, expected) in changes.items():
        marker = work/"calls"/f"{label}-{key}"
        marker.unlink(missing_ok=True)
        env = dict(os.environ, SESSION_RESULT=key, SESSION_CHANGED=str(marker))
        actual = subprocess.check_output([exe, label], env=env, text=True, timeout=60)
        assert marker.read_text() == name
        assert actual == expected+"\n" and actual != baseline, (
            "K result discarded", label, key, actual, expected)
        verified.append(key)
    section.setdefault("result_changes_verified", {})[label] = verified
    print("Verified public result", label, verified, flush=True)


def wire_observer(name):
    """Instrument the generated binding after the native call succeeds."""
    if name not in ("sa_encode", "sa_send"):
        return ""
    # Only the isolated reader and writer probes set these variables. Capture the
    # actual bytes being returned to the adapter, including any challenge.
    return '''
    if st == 0 && out_ret > 0 {
        if let Some(dir) = std::env::var_os("SESSION_WIRE") {
            let bytes = &mut BUFFER[..out_ret as usize];
            if std::env::var("SESSION_CHANGE").as_deref() == Ok("NAME") {
                let at = bytes.iter().position(|&b| b == b'1').unwrap();
                bytes[at] = b'7';
            }
            if std::env::var("SESSION_CHANGE").as_deref() == Ok("invalid") {
                bytes[0] = b'!';
            }
            std::fs::write(std::path::Path::new(&dir).join("NAME"), bytes).unwrap();
        }
    }'''.replace("NAME", name).replace("BUFFER", "dst" if name == "sa_encode" else "line")


def wire_checks(exe, label, work, expected, section):
    # Compare exactly what the Write implementation received. When K
    # and Rust agree, discarding the native result is indistinguishable
    # unless one return value changes while all calls still succeed.
    baseline = expected.encode()
    assert baseline.endswith(b"\n") and b"1" in baseline
    verified = []
    for change in ("original", "sa_encode", "sa_send"):
        path = work/"calls"/(label+"-wire-"+change)
        path.mkdir()
        env = dict(os.environ, SESSION_WIRE=str(path), SESSION_CHANGE=change)
        stream = subprocess.check_output([exe, label], env=env, timeout=60)
        payload = (path/"sa_encode").read_bytes()
        line = (path/"sa_send").read_bytes()
        (path/"writer").write_bytes(stream)
        changed = baseline.replace(b"1", b"7", 1)
        assert payload + b"\n" == (changed if change=="sa_encode" else baseline)
        assert line == (baseline if change=="original" else changed), ("K payload discarded", label, change)
        assert stream == line, ("K line discarded", label, change)
        verified.append(change)
    section.setdefault("wire_bytes_verified", {})[label] = verified
    print("Verified wire bytes", label, verified, flush=True)


def receive_checks(exe, label, work, expected, section):
    # The probes print the public typed result, including one prefix
    # for the deep unknown-field case. Only the successful K return
    # changes. The input supplied by the Rust reader stays untouched.
    baseline = expected.encode().removeprefix(b"unknown ").removesuffix(b"\n")
    assert b"1" in baseline
    verified = []
    for change in ("original", "sa_encode"):
        path = work/"calls"/(label+"-read-"+change)
        path.mkdir()
        env = dict(os.environ, SESSION_WIRE=str(path), SESSION_CHANGE=change)
        result = subprocess.check_output([exe, label], env=env, timeout=60)
        payload = (path/"sa_encode").read_bytes()
        (path/"reader").write_bytes(result)
        wanted = baseline if change == "original" else baseline.replace(b"1", b"7", 1)
        assert payload == wanted, ("unexpected K record", label, change, payload, wanted)
        assert result == expected.encode().replace(baseline, wanted), ("K record discarded", label, change)
        verified.append(change)
    # Deliberately corrupt a successful normalization. Serde can recover
    # the original typed item. Verify that the detector sees this path.
    path = work/"calls"/(label+"-invalid")
    path.mkdir()
    env = dict(os.environ, SESSION_WIRE=str(path), SESSION_CHANGE="invalid",
               SESSION_RECOVERY=str(path/"original"))
    result = subprocess.check_output([exe, label], env=env, timeout=60)
    assert (path/"sa_encode").read_bytes() == b"!"+baseline[1:]
    assert result == expected.encode() and (path/"original").stat().st_size>0
    section.setdefault("recovery_detector_verified", []).append(label)
    section.setdefault("read_values_verified", {})[label] = verified
    print("Verified received record", label, verified, flush=True)


def observe(abi, crate, work):
    src = crate / "src/lib.rs"
    assert '"/port.rs"' in src.read_text()
    code = src.read_text().replace('"/port.rs"', '"/observed.rs"')
    parsed = "let item = serde_json::from_slice(line)?;"
    assert code.count(parsed) == 1
    src.write_text(code.replace(parsed, parsed + """
    if let Some(marker) = std::env::var_os("SESSION_RECOVERY") {
        std::fs::write(marker, line).unwrap();
    }"""))
    os.environ.pop("SESSION_RESULT", None)
    os.environ["SESSION_RECOVERY"] = str(work/"calls"/"recovered")
    bindings = (abi/"port.rs").read_text()
    def probe(m):
        name = m[1]
        return '''    if std::env::var("SESSION_SKIP_K").as_deref() == Ok("NAME") {
        std::fs::write(std::env::var_os("SESSION_SKIPPED").unwrap(), "NAME").unwrap();
        return Err(LaserError::ContractViolation);
    }
'''.replace("NAME", name) + m[0] + result_observer(name) + wire_observer(name) + '''
    if st == 0 {
        if let Some(dir) = std::env::var_os("SESSION_HITS") {
            std::fs::write(std::path::Path::new(&dir).join("NAME"), b"").unwrap();
        }
    }'''.replace("NAME", name)
    code,n = re.subn(r"(?m)^    let st = unsafe \{ laser_(s[ae]_\w+)\(.*$", probe, bindings)
    assert n > 0
    (abi/"observed.rs").write_text(code)
    os.environ.pop("SESSION_SKIP_K", None)
    os.environ.pop("SESSION_WIRE", None)
    os.environ.pop("SESSION_CHANGE", None)
    root = work/"calls"
    if root.exists():
        shutil.rmtree(root)
    root.mkdir()
    return root

def track(root, label):
    path = root / label
    path.mkdir()
    os.environ["SESSION_HITS"] = str(path)

def negative(root, section, commands, workspace):
    os.environ.pop("SESSION_HITS", None)
    hits = {label: sorted(p.name for p in (root/label).iterdir()) for label in commands}
    section["runtime_calls"] = hits
    seen = set().union(*hits.values())
    required = set(Path("oracle/required.txt").read_text().split())
    print("K calls", hits, flush=True)
    assert required and required <= seen, ("K binding skipped", sorted(required-seen))
    # Prefer the smallest exercising command. A missing runtime hit also
    # fails the check when a Rust fallback returns the same output.
    failures = {}
    marker = root/"skipped"
    for name in sorted(seen):
        label = next(k for k in commands if name in hits[k])
        marker.unlink(missing_ok=True)
        args = commands[label]
        if label=="probe" and (root.parent/"probe").exists():
            shutil.rmtree(root.parent/"probe")
        env = dict(os.environ, SESSION_SKIP_K=name, SESSION_SKIPPED=str(marker))
        p = subprocess.run(args, cwd=workspace, env=env, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180)
        (root/(name+".log")).write_text(p.stdout)
        assert marker.is_file() and marker.read_text() == name, (name,p.stdout[-1200:])
        if p.returncode == 0:
            assert label=="vectors" and (p.stdout+Path("oracle/private.lsrk").read_text()
                   != (root.parent/"vectors.lsrk").read_text()), ("installed check accepted skipped K",name,label)
        elif label not in ("vectors","probe"):
            assert "test result: FAILED" in p.stdout, (name,p.stdout[-1200:])
        failures[name] = label
        print("Rejected skip", name, label, flush=True)
    section["skip_rejected"] = failures


def entry_checks(exe, installed, work, run, section):
    """Compare each public operation separately with the Rust oracle."""
    receive = ("sa_fill", "sa_receive", "sa_plan", "sa_encode")
    entries = {"receive": receive, "receive_handle": receive, "receive_deep": receive, "receive_record": receive,
               "send": ("sa_plan", "sa_encode", "sa_send", "sa_write")}
    for label in ("send_deep", "send_value", "send_record"):
        entries[label] = entries["send"]
    entries.update({key: (name,) for key, (name, _) in CHALLENGES.items()})
    entries["receive_ended"] = receive + ("sa_is_zero",)
    entries["receive_diagnostic"] = receive + ("sa_visit",)
    entries["receive"] += ("sa_struct",)
    entries["receive_handle"] += ("sa_visit",)
    entries["send_deep"] += ("sa_visit",)
    entries["display"] = ("sa_plan", "sa_format")
    results = {}
    if installed:
        section["entry_skip_rejected"] = {}
    for label, required in entries.items():
        if installed:
            track(work/"calls", label)
        results[label] = run(exe, label)
        assert results[label].strip()
        if not installed:
            continue
        hits = {p.name for p in (work/"calls"/label).iterdir()}
        missing = set(required)-hits
        assert not missing, ("K binding skipped", label, sorted(missing))
        os.environ.pop("SESSION_HITS", None)
        if label.startswith("send"):
            wire_checks(exe, label, work, results[label], section)
        if label.startswith("receive"):
            receive_checks(exe, label, work, results[label], section)
        if label in CHALLENGES:
            result_checks(exe, label, work, results[label], section)
        # A binding error and a rejected input both map to None. The
        # false-to-true challenge above covers that result separately.
        if label == "parse_reject":
            continue
        rejected = []
        for name in required:
            marker = work/"calls"/"skipped"
            marker.unlink(missing_ok=True)
            env = dict(os.environ, SESSION_SKIP_K=name, SESSION_SKIPPED=str(marker))
            p = subprocess.run([exe, label], env=env, text=True, timeout=60,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            (work/"calls"/f"{label}-{name}.log").write_text(p.stdout)
            assert marker.is_file() and marker.read_text() == name
            assert p.returncode != 0 or (label == "parse_checkpoint" and
                   p.stdout == "None\n" and p.stdout != results[label]), ("accepted skipped call", label, name)
            rejected.append(name)
        section["entry_skip_rejected"][label] = rejected
        print("Rejected entry skips", label, rejected, flush=True)
    return results

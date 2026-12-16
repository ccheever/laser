"""Instrument a scratch copy of the ABI wrappers, never the Rust tests."""
import os
from pathlib import Path
import re
import shutil
import subprocess

# The decision to ask for a checkpoint, walk a directory or read a
# token source can be invisible in the final reply. Trace the effect
# itself in the temporary adapter, downstream of the decision.
EFFECTS = {
    "se_checkpoint": "self.client.checkpoint()",
    "se_directory": "fs::read_dir(&path)",
    "se_token": "exact_session::authored::Sources::read(&self.copy)",
}


def observe_effects(source):
    for name, expr in EFFECTS.items():
        assert expr in source, ("missing adapter effect", name)
        traced = '''{
            if std::env::var("SESSION_WATCH").as_deref() == Ok("NAME") {
                std::fs::write(std::env::var_os("SESSION_EFFECT").unwrap(), "NAME").unwrap();
            }
            EXPRESSION
        }'''.replace("NAME", name).replace("EXPRESSION", expr)
        source = source.replace(expr, traced)
    return source


def exercise(root, args, workspace, label, env):
    if label == "probe":
        shutil.rmtree(root.parent/"probe", ignore_errors=True)
    return subprocess.run(args, cwd=workspace, env=env, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=180)


def observe(abi, crate, work):
    src = crate / "src/lib.rs"
    assert '"/port.rs"' in src.read_text()
    src.write_text(observe_effects(src.read_text()).replace('"/port.rs"', '"/observed.rs"'))
    bindings = (abi/"port.rs").read_text()
    def probe(m):
        name = m[1]
        return '''    if std::env::var("SESSION_SKIP_K").as_deref() == Ok("NAME") {
        std::fs::write(std::env::var_os("SESSION_SKIPPED").unwrap(), "NAME").unwrap();
        return Err(LaserError::ContractViolation);
    }
'''.replace("NAME", name) + m[0] + perturb_wrapper(name) + output_wrapper(name) + '''
    if st == 0 {
        if let Some(dir) = std::env::var_os("SESSION_HITS") {
            std::fs::write(std::path::Path::new(&dir).join("NAME"), b"").unwrap();
        }
    }'''.replace("NAME", name)
    code,n = re.subn(r"(?m)^    let st = unsafe \{ laser_(s[ae]_\w+)\(.*$", probe, bindings)
    assert n > 0
    (abi/"observed.rs").write_text(code)
    os.environ.pop("SESSION_SKIP_K", None)
    os.environ.pop("SESSION_CHANGE", None)
    os.environ.pop("SESSION_WATCH", None)
    os.environ.pop("SESSION_OUTPUT", None)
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


# Change an actual output after the ABI call, preserving its success
# status. Use refusal codes for sizes so no control asks the allocator
# for a huge buffer. Steps either terminate or take an alternate path.
CHANGES = {
    "se_about": "!out_ret",
    "se_act": "70",
    "se_append": "u32::MAX",
    "se_capacity": "u32::MAX",
    "se_capture": "!out_ret",
    "se_capture_need": "u64::MAX",
    "se_checkpoint": "!out_ret",
    "se_clear": "out_ret ^ 1",
    "se_copy": "5",
    "se_design": "-1",
    "se_digest": "!out_ret",
    "se_directory": "0",
    "se_disposition": "(out_ret + 1) % 3",
    "se_drain": "0",
    "se_error": "out_ret % 3 + 1",
    "se_remint": "u32::MAX",
    "se_header": "u64::MAX",
    "se_payload": "u64::MAX",
    "se_finish": "8",
    "se_changed": "!out_ret",
    "se_needs": "u64::MAX",
    "se_note": "0",
    "se_preimage": "!out_ret",
    "se_present": "0",
    "se_probe": "!out_ret",
    "se_read": "0",
    "se_read_error": "0",
    "se_reopen": "0",
    "se_row": "false",
    "se_slice": "0",
    "se_spawn": "u64::MAX",
    "se_stage_record": "!out_ret",
    "se_start": "12",
    "se_style": "90",
    "se_token": "0",
    "se_walk": "u64::MAX",
}


def perturb_wrapper(name):
    if name not in CHANGES:
        return ""
    return '''
    if st == 0 && std::env::var("SESSION_CHANGE").as_deref() == Ok("NAME") {
        let changed = CHANGE_EXPR;
        if out_ret != changed {
            // Parallel Rust test threads may reach the same binding.
            let path = std::env::var_os("SESSION_CHANGED").unwrap();
            match std::fs::OpenOptions::new().create_new(true).write(true).open(path) {
                Ok(mut file) => {
                    use std::io::Write;
                    write!(file, "NAME {out_ret} {changed}").unwrap();
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("marking changed return: {e}"),
            }
            out_ret = changed;
        }
    }'''.replace("NAME", name).replace("CHANGE_EXPR", CHANGES[name])


def perturb(root, section, commands, workspace, expected):
    os.environ.pop("SESSION_HITS", None)
    hits = section["runtime_calls"]
    required = set(Path("oracle/required.txt").read_text().split())
    assert set(CHANGES) == required
    outcomes = {}
    for name in sorted(required):
        marker = root/(name+".changed")
        for label, args in commands.items():
            if name not in hits[label]:
                continue
            marker.unlink(missing_ok=True)
            env = dict(os.environ, SESSION_CHANGE=name, SESSION_CHANGED=str(marker))
            if name in EFFECTS:
                baseline = root/(name+"-"+label+".original")
                altered = root/(name+"-"+label+".altered")
                baseline.unlink(missing_ok=True)
                altered.unlink(missing_ok=True)
                normal = dict(os.environ, SESSION_WATCH=name, SESSION_EFFECT=str(baseline))
                reference = exercise(root, args, workspace, label, normal)
                assert reference.returncode == 0, (name,reference.stderr[-500:])
                if label == "probe":
                    assert reference.stdout == expected
                env.update(SESSION_WATCH=name, SESSION_EFFECT=str(altered))
            p = exercise(root, args, workspace, label, env)
            (root/(name+"-"+label+".change.log")).write_text(p.stdout+p.stderr)
            if not marker.exists():
                continue
            binding, before, after = marker.read_text().split()
            assert binding == name and before != after
            if name in EFFECTS:
                assert p.returncode == 0, (name,p.stderr[-500:])
                if baseline.exists() == altered.exists():
                    continue
                section.setdefault("changed_effects", {})[name] = [baseline.exists(), altered.exists()]
            elif label == "probe":
                if p.returncode == 0:
                    if p.stdout == expected:
                        continue
                else:
                    assert p.returncode == 101 and "panicked at" in p.stderr, (name,p.stderr[-500:])
            else:
                if p.returncode == 0:
                    continue
                assert "test result: FAILED" in p.stdout, (name,p.stderr[-500:])
            outcomes[name] = label
            print("Rejected changed return", name, label, flush=True)
            break
        assert name in outcomes, ("installed adapter ignored changed K answer", name)
    section["return_change_rejected"] = outcomes


# Leave successful ABI calls successful. Change one piece of returned
# data and predict its downstream effect, independently of CHANGES.
CONTRACT = 'component App:\n  view:\n    text "Hi"\n\n'
OUTPUTS = {
    "se_digest": ('out_ret && source == b"test" && design == b"A"', "dst[..16].fill(b'7')"),
    "se_design": ('out_ret == 7 && &dst[..7] == b"a.forma"', "dst[0] = b'b'"),
    "se_read_error": ('out_ret > 0 && path.ends_with(b"no-such.forma")', "dst[0] = b'c'"),
    "se_note": ("code == 10 && out_ret > 0", "dst[out_ret as usize - 1] = b'!'"),
    "se_preimage": ('!out_ret && wanted == b"stale"', "held[0] = b'X'"),
    "se_capture": (f'out_ret && path.is_empty() && body.len() == {len(CONTRACT)}',
                   f"data[{CONTRACT.index('H')}] = b'X'"),
    # A packed byte span and a restoration action, not buffer arguments.
    "se_slice": (f'item == 0 && !path && out_ret == {len(CONTRACT)}', "out_ret -= 1"),
    "se_copy": ("step == 1 && out_ret == 2", "out_ret = 4"),
    "se_row": ("out_ret && dst[2] == 1 << 63", "dst[2] ^= 1"),
    "se_append": ("out_ret != u32::MAX && tag == 7 && scalar == 1 << 63",
                  "rows[3 + (rows[0] as usize - 1) * 6 + 2] ^= 1"),
    "se_payload": ("out_ret == 0 && item.tag == 0", "slots[index as usize].item.detail = 42"),
    "se_header": (r'out_ret == 0 && value == b"\0"', "bytes[slots[index as usize].end as usize - 1] = b'A'"),
    "se_about": ("out_ret", "state[4] = 6001"),
    "se_present": ("step == 3 && out_ret == 1", "state[3] = 6002"),
    "se_finish": ("tag == 3 && out_ret == 5", "state[0] = 6003"),
    "se_style": ("step == 2 && out_ret == 3", "state[4] = 6004"),
    "se_reopen": ("step == 1 && out_ret == 2", "state[2] = 6005"),
    "se_clear": ("out_ret == 0 && rows.len() >= 3", "rows[0] = 1"),
}


def output_wrapper(name):
    if name not in OUTPUTS:
        return ""
    guard, change = OUTPUTS[name]
    return f'''
    if st == 0 && std::env::var("SESSION_OUTPUT").as_deref() == Ok("{name}") && ({guard}) {{
        {change};
        std::fs::write(std::env::var_os("SESSION_OUTPUT_MARKER").unwrap(), "{name}").unwrap();
    }}'''


def verify_outputs(root, section, args, workspace, expected):
    import json
    os.environ.pop("SESSION_HITS", None)

    def line(prefix):
        value, = (s for s in expected.splitlines() if s.startswith(prefix))
        return value

    digest = line("digest ")
    preimage = line("preimage ")
    held = preimage.index("The host built ") + len("The host built ")
    restored = line("restored ")
    assert restored == "restored " + json.dumps(CONTRACT)
    changes = {
        "se_digest": (digest, "digest " + "7"*16),
        "se_design": (digest, line("alternate ").replace("alternate ", "digest ")),
        "se_read_error": ("revision Cannot read", "revision cannot read"),
        "se_note": (preimage, preimage[:-1] + "!"),
        "se_preimage": (preimage, preimage[:held] + "X" + preimage[held+1:]),
        "se_capture": (restored, restored.replace("Hi", "Xi")),
        "se_slice": (restored, "restored " + json.dumps(CONTRACT[:-1])),
        "se_copy": (restored, restored.replace("Hi", "Yo")),
    }
    # The installed journal probe compares reconstructed typed values.
    failures = {
        "se_row": "9223372036854775809", "se_append": "9223372036854775809",
        "se_about": "6001", "se_present": "6002", "se_finish": "6003",
        "se_style": "6004", "se_reopen": "6005",
        "se_payload": "status: 42", "se_header": '"A"', "se_clear": "left: 1",
    }
    assert changes.keys() | failures.keys() == OUTPUTS.keys()
    outcomes = {}
    for name in OUTPUTS:
        marker = root/(name+".output")
        marker.unlink(missing_ok=True)
        env = dict(os.environ, SESSION_OUTPUT=name, SESSION_OUTPUT_MARKER=str(marker))
        p = exercise(root, args, workspace, "probe", env)
        (root/(name+".output.log")).write_text(p.stdout+p.stderr)
        assert marker.is_file() and marker.read_text() == name, (name,p.stderr[-500:])
        if name in changes:
            old, new = changes[name]
            assert old != new and expected.count(old) == 1
            assert p.returncode == 0 and p.stdout == expected.replace(old,new), (
                "adapter ignored or misused K output", name, p.stdout, p.stderr[-500:])
            outcomes[name] = "exact output"
        else:
            assert p.returncode == 101 and "assertion" in p.stderr and failures[name] in p.stderr, (
                name,p.stderr[-900:])
            outcomes[name] = "typed comparison"
        print("Verified changed output", name, flush=True)
    section["output_changes_verified"] = outcomes

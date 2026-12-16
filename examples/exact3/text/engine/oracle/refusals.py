"""Reuse only complete, previously rejected, byte-identical mutant tests.

Every positive suite runs again, and enters the digest in order. The generated
units are self-contained, including all K fragments and recorded Rust answers.
No integration test, ABI fault or positive replay can use this cache.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
from assemble import here, scratch

ledger = here / "mutation-checks.json"
reused = "# verified mutation "


def digest(data):
    return hashlib.sha256(data).hexdigest()


def environment(pin, rust, root):
    vendor = hashlib.sha256()
    for path in sorted((root / "vendor").rglob("*")):
        if path.is_file():
            vendor.update(str(path.relative_to(root)).encode() + b"\0")
            vendor.update(hashlib.sha256(path.read_bytes()).digest())
    return dict(compiler=pin, rust=rust, host=platform.system()+"/"+platform.machine(),
                vendor=vendor.hexdigest(), verifier=digest((root/"oracle/test_report.py").read_bytes()),
                command="$LASER test {} --target=native64 --native-timeout-ms 3600000 --json")


class Replays:
    def __init__(self, group, env, rows):
        self.group = group
        self.rows = rows
        self.observed = False
        self.controls = hashlib.sha256(json.dumps(env, sort_keys=True).encode())

    def control(self, filename, source):
        self.observed = True
        self.controls.update(filename.encode()+b"\0"+hashlib.sha256(source).digest())

    def key(self, filename, source, count):
        assert self.observed and count > 0
        result = self.controls.copy()
        result.update(f"{self.group}/{filename}/{count}\0".encode())
        result.update(source)
        return result.hexdigest()

    def previous(self, filename, source):
        row = self.rows.get(Path(filename).stem)
        if row and os.environ.get("ENGINE_REFRESH_FAULTS") != "1":
            count, expected = row
            if self.key(filename, source, count) == expected:
                return count, expected
        return None


def load(pin, rust):
    group = "core" if Path.cwd() == here else Path.cwd().name
    env = environment(pin, rust, here)
    table = json.loads(ledger.read_text()) if ledger.is_file() else {}
    rows = table.get("checks", {}).get(group, {}) if table.get("inputs") == env else {}
    return Replays(group, env, rows)


def collect(group, root, tmp, env):
    folder = root if group == "core" else root/group
    ev = json.loads((folder/"evidence.json").read_text())
    assert ev["ok"] and ev["compiler_pin"] == env["compiler"] and ev["rust_pin"] == env["rust"]
    assert environment(ev["compiler_pin"], ev["rust_pin"], root) == env
    data = ev["rungs"]["2"]
    failed = data["mutations_refused"]
    stream = Replays(group, env, {})
    controls = set()
    for command in data["commands"]:
        if command.startswith(reused):
            filename, previous = command.removeprefix(reused).split()
        elif command.startswith("$LASER test "):
            filename = command.split()[2]
            assert command == env["command"].format(filename), command
            previous = None
        else:
            continue
        assert re.fullmatch(r"\w+\.lsrk", filename), filename
        path = tmp / filename
        source = path.read_bytes()
        name = path.stem
        if name in failed:
            assert controls and name not in stream.rows
            key = stream.key(filename, source, failed[name])
            assert previous is None or key == previous, filename
            stream.rows[name] = [failed[name], key]
        else:
            assert previous is None and name not in controls
            controls.add(name)
            stream.control(filename, source)
    assert stream.rows.keys() == failed.keys(), group
    return stream.rows


def write(env, rows):
    body = dict(inputs=env, checks=rows)
    path = ledger.with_suffix(".tmp")
    path.write_text(json.dumps(body, indent=2, sort_keys=True)+"\n")
    path.replace(ledger)
    print("Verified targeted mutations", sum(map(len, rows.values())))


if __name__ == "__main__":
    from run import compiler_pin, rust_pin
    env = environment(compiler_pin(), rust_pin, here)
    main = json.loads((here/"evidence.json").read_text())
    groups = main["combined"]["checks"]
    rows = {"core": collect("core", here, scratch, env)}
    for group in groups:
        root = scratch/"group_checks"/group/"examples/exact3/text/engine"
        rows[group] = collect(group, root, scratch/group, env)
    import sample_check
    sample_check.validate(env, scratch)
    write(env, rows)

"""Activate the pinned startup body with an explicit replacement for win32::run."""
import json
import re
import os
from pathlib import Path


def startup(window, tree, d, run, traces=None):
    src = (window/"src/main.rs").read_text()
    active = src.split("#[cfg(not(windows))]")[0].replace("#[cfg(windows)]", "")
    active = active.replace("mod win32;", Path("oracle/startup.rs").read_text())
    active = active.replace("cfg!(windows)", "true")
    example = window/"examples/port_startup.rs"
    example.parent.mkdir(exist_ok=True)
    example.write_text(active)
    run("cargo", "build", "--offline", "--locked", "-p", "exact-windows",
        "--example", "port_startup", "--bin", "exact-windows", cwd=tree)
    example.unlink()
    debug = Path(os.environ["CARGO_TARGET_DIR"])/"debug"
    (d/"malformed.plan").write_bytes(b"bad")
    samples = []
    os.environ.pop("WINDOW_FAIL", None)
    for windows, args, fails, error in [
            (False, [], False, True),
            (True, [], False, True),
            (True, ["one", "two"], False, True),
            (True, ["missing.plan"], False, True),
            (True, ["malformed.plan"], False, True),
            (True, ["tally.plan"], False, False),
            (True, ["tally.plan"], True, True)]:
        path = debug/("examples/port_startup" if windows else "exact-windows")
        if fails:
            os.environ["WINDOW_FAIL"] = "1"
        answer = run(path, *args, cwd=d, reject=error)
        if traces is not None:
            pattern = r"^K_RETURN main win_(\w+)\n"
            traces.append(re.findall(pattern,answer,re.M))
            answer = re.sub(pattern,"",answer,flags=re.M)
        assert not error or answer.startswith("Error: "),answer
        message = json.loads(answer[7:]) if error else ""
        samples.append([windows, args, fails, message])
    os.environ.pop("WINDOW_FAIL", None)
    return samples


def literal(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in s.encode())+'"'


def startup_cases(samples):
    for i, (windows, args, _, message) in enumerate(samples):
        path = json.dumps(args[0]) if args else ""
        detail = message.split(": ",1)[-1] if i in (3,4) else ""
        yield (f"@export_abi\npub fn test_win_start_{i}() -> bool:\n"
               f"\treturn win_start_case(windows: {str(windows).lower()},argc: {len(args)},"
               f"failure: {[0,0,0,1,2,0,3][i]},path: {literal(path)},"
               f"detail: {literal(detail)},want: {literal(message)})\n")

"""Inject one omitted K call per run into a private copy of the generated ABI."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

w, d, r, overlay = (Path(os.environ[k]) for k in ("W", "D", "R", "OVERLAY"))
root = Path(tempfile.mkdtemp(dir=w))
src = root/"src"
shutil.copytree(overlay/"game/input/src", src)
abi = src/"k.rs"
original = abi.read_text()
names = set(re.findall(r"pub fn (gi_\w+)\(", original))
assert names
# Simulate a successful return with empty output and no side effects.
# For iteration/lookup, the empty value is an absent ordinal.
def omit(match):
    name = match[1]
    result = "u32::MAX" if name in {"gi_each", "gi_prompt", "gi_axis_config", "gi_key_code", "gi_ordinal"} else "Default::default()"
    return match[0]+f'''
    if std::env::var("SKIP_INPUT_K").as_deref() == Ok("{name}") {{
        eprintln!("skipped {name}");
        return Ok({result});
    }}'''

abi.write_text(re.sub(r"pub fn (gi_\w+)\([^\n]*?\) -> Result<[^\n]*?\{", omit, original))
assert abi.read_text().count("skipped gi_") == len(names)
# The unit module needs private methods. Compile it and the original
# integration suites into one test executable with the same type surface.
lib = src/"lib.rs"
with lib.open("a") as out:
    print("\nextern crate self as exact_game_input;", file=out)
    for path in [*sorted((r/"input/tests").glob("*.rs")), d/"oracle/surface.rs"]:
        print(f'#[path={json.dumps(str(path))}] mod check_{path.stem};', file=out)
    print(f'#[cfg(exact_input_delivery_refusals)] #[path={json.dumps(str(d/"oracle/delivery.rs"))}] mod check_delivery;',file=out)

def build(delivery):
    exe = root/("delivery" if delivery else "test")
    flags = ["--cfg", "exact_input_delivery_refusals"] if delivery else []
    subprocess.run(["rustc", "--edition=2021", "--test", "--crate-name", "exact_game_input",
                    "-C", "overflow-checks=yes", "-L", f"native={w}", "@"+str(w/"integrate-args"),
                    *flags, str(lib), "-o", str(exe)], check=True, cwd=r,
                   env=dict(os.environ, CARGO_PKG_NAME="exact-game-input"))
    return [str(exe), "--test-threads=1", *(["check_delivery::"] if delivery else [])]

failed = []
for delivery in [False, True]:
    command = build(delivery)
    group = [n for n in sorted(names) if (n=="gi_delivery_args")==delivery]
    for name in ["", *group]:
        result = subprocess.run(command, env=dict(os.environ, SKIP_INPUT_K=name),
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
        log = result.stdout.decode(errors="replace")
        (root/(name or command[0].split("/")[-1]+"-base")).with_suffix(".log").write_text(log)
        if not name:
            assert result.returncode == 0 and re.search(r"test result: ok\. [1-9]", log), log[-1500:]
        elif result.returncode == 101 and "test result: FAILED" in log and "skipped "+name in log:
            print("refused", name, flush=True)
        else:
            failed.append(name)
if failed:
    raise SystemExit(f"unrefused skips or harness errors: {failed} in {root}")
print("tested", len(names))

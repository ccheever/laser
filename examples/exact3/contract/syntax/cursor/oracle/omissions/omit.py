"""Compare the installed adapter with stock Rust, omitting one binding per trial."""
from pathlib import Path
import os
import re
import resource
import subprocess
import sys

probe = Path(__file__).resolve().parent
checked = Path("checked")
targets = (probe / "targets.txt").read_text().splitlines()


def entries(root):
    return {name for f in root.rglob("*.rs")
            for name in re.findall(r"syntax_ffi::(cs_\w+)", f.read_text())}


def inject():
    used = entries(checked / "work/contract/syntax/src")
    lex = entries(probe.parents[2] / "oracle/adapter")
    names = [row.split()[0] for row in targets]
    assert names == sorted(used - lex), sorted(set(names) ^ (used - lex))
    abi = (checked / "ffi/abi/syntax.rs").read_text()
    for name in names:
        pat = rf"(?m)^(pub fn {name}\([^\n]* -> Result<[^\n]*\{{)$"
        guard = f'''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| {{
        eprintln!("called {name}");
        std::env::var("CS_SKIP").as_deref() == Ok("{name}")
    }}) {{ return Ok(Default::default()); }}'''
        abi, n = re.subn(pat, lambda m: m[1]+guard, abi)
        assert n == 1, (name, n)
    Path("skip.rs").write_text(abi)


def run(driver, name=""):
    dest = Path(name or driver + "-control")
    dest.mkdir()
    with (dest / "stderr").open("wb") as err, (dest / "stdout").open("wb") as out:
        result = subprocess.run([Path.cwd() / driver / "run"], cwd=dest,
                                stdout=out, stderr=err, timeout=60,
                                env={**os.environ, "CS_SKIP": name})
    log = (dest / "stderr").read_text()
    if name:
        assert "called " + name in log.splitlines(), name
    if result.returncode:
        assert name and "panicked at" in log, (driver, name, result.returncode)
        return "panic"
    if driver == "match":
        for path in sorted((checked / "match_probe").glob("*.bin")):
            if (dest / path.name).read_bytes() != (checked / path.name).read_bytes():
                return "different " + path.name
    elif driver != "stock":
        original = (checked / "repair_probe/stock/answers" if driver == "repair"
                    else Path("stock-control/stdout"))
        if original.read_bytes() != (dest / "stdout").read_bytes():
            return "different " + driver
    return "same"


def compare():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    assert len(list((checked / "match_probe").glob("*.bin"))) == 11
    for driver in ("stock", "output", "match", "repair"):
        assert run(driver) == "same", driver
    panics = 0
    for row in targets:
        name, driver = row.split()
        observed = run(driver, name)
        assert observed != "same", (name, driver)
        print(name, driver, observed, flush=True)
        panics += observed == "panic"
    print(len(targets), "omissions detected,", len(targets)-panics,
          "output differences and", panics, "panics")


if sys.argv[1:] == ["inject"]:
    inject()
else:
    assert sys.argv[1:] == ["compare"]
    compare()

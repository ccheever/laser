"""Compare the joined native and Wasm ABIs to the original root_manifest_input."""
import json
import os
from pathlib import Path
import subprocess
import sys

import compiler_guard
from lock_compare import digest

MAIN = """
fn main() {
    let raw = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut stdout = std::io::stdout().lock();
    use std::io::Write;
    match root_manifest_input(&raw) {
        Ok(text) => { stdout.write_all(&[0]).unwrap(); stdout.write_all(text.as_bytes()).unwrap(); }
        Err(err) => { stdout.write_all(&[1]).unwrap(); write!(stdout, "{err}").unwrap(); }
    }
}
"""


def compare(work, rust, cargo):
    folder = work / "manifest-compare"
    folder.mkdir(exist_ok=True)
    joined = work / "joined"
    oracle = Path(__file__).resolve().parent
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]

    def run(*args):
        return subprocess.run(args, check=True, cwd=folder, env=env, stdout=subprocess.PIPE).stdout

    source = (rust / "apple/tool/src/build/catalogue.rs").read_text()
    start = source.index("pub(super) fn root_manifest_input")
    body = source[start:source.index("\n}", start) + 2]
    (folder / "reference.rs").write_text(
        "type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;\n"
        "mod original {\nuse super::Result;\n" + body + "\n}\n"
        "use original::root_manifest_input;\n" + MAIN)
    libs = list((cargo / "debug").rglob("*.rlib"))
    toml, = [p for p in libs if p.name.startswith("libtoml-")]
    deps = [arg for p in sorted({lib.parent for lib in libs}) for arg in ("-L", "dependency=" + str(p))]
    run("rustc", "--edition=2021", "reference.rs", "--extern", "toml=" + str(toml), *deps, "-o", "reference")
    run("cc", "-O2", "-I", joined / "abi", oracle / "manifest_compare.c", joined / "libat.a", "-o", "native")
    cases = [(rust / "Cargo.toml").read_bytes(),
             b"[workspace]\nmembers=['a']\nexclude=[]\ndefault-members=[]\nresolver='3'\n[profile.dev]\ndebug=0",
             b"workspace={members=[]}", b"workspace=[]", b"x=", b"x\xff", b"a\xf0\x90", b"x\xe2\x9a "]
    reports = []
    for i, data in enumerate(cases):
        path = folder / f"input-{i}"
        path.write_bytes(data)
        expected = run(folder / "reference", path)
        actual = {"native": run(folder / "native", path),
                  "wasm": run("node", oracle / "manifest_compare.js", joined / "joined.wasm", path)}
        for key, answer in actual.items():
            if answer != expected:
                (folder / f"rust-{i}").write_bytes(expected)
                (folder / f"{key}-{i}").write_bytes(answer)
                raise ValueError(f"{key} differs for input {i}")
        reports.append(dict(input_sha256=digest(data), error=bool(expected[0]),
                            bytes=len(expected)-1, output_sha256=digest(expected[1:])))
    return dict(cases=reports, native=len(cases), wasm=len(cases))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("pass a locked exact-apple-tool Cargo target directory")
    pin = compiler_guard.identity()
    work = Path(os.environ["AT_WORK"]).resolve()
    build = json.loads((work / "joined-targets.json").read_text())
    if build["failures"] or any(build[k] != v for k, v in pin.items()):
        raise ValueError("need a passing targets check on the current compiler")
    if build["exact3_pin"] != os.environ["EXACT3_PIN"]:
        raise ValueError("different reference pin")
    graph = build["joined"]["sha256"]
    if digest((work / "joined/apple_join.lsrk").read_bytes()) != graph:
        raise ValueError("joined source changed")
    result = compare(work, Path(os.environ["RUST_TREE"]).resolve(), Path(sys.argv[1]).resolve())
    compiler_guard.verify(pin)
    report = dict(**pin, exact3_pin=build["exact3_pin"], graph=graph, **result)
    (work / "manifest-compare.json").write_text(json.dumps(report, indent=2) + "\n")
    print(result["native"], result["wasm"], result["cases"][0])

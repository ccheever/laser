"""Replay only the mutated copy with the checked-in Rust vectors."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

def source(module):
    path = Path(module + ".lsrk")
    if module == "local_calls" and not path.exists():
        path = Path("shared")/path
    return path.read_text()

def joined(name, body):
    import cases
    import deps
    if name == "strings":
        inputs = list(cases.vectors(Path("oracle/writer.bin").read_bytes()))
        assert inputs
        tests = source("oracle/replay") + ''.join(inputs).replace("    ", "\t")
    else:
        tests = Path("oracle", name + "_cases.txt").read_text()
        if Path("oracle", name + ".lsrk").exists():
            tests = source("oracle/"+name) + tests
        if name == "host":
            body = deps.crypto() + body
        if name == "payloads":
            body=source("turn_host")+body
        if name == "methods":
            body = deps.methods()+body
        if name == "origins":
            body = deps.origins() + body
        if name in ("host", "actor", "local", "capsec", "reader"):
            body = source("wire") + body
        if name in ("host", "actor", "local", "capsec", "reader", "wire"):
            body = source("strings") + body
        if name in ("host","actor","local","capsec","reader","wire","runtime","carrier","lib","typed","origins","intl","names"):
            body = source("vendor/base/text") + body
    assert tests.count("pub fn test_ibx_")
    return body + tests, tests.count("pub fn test_ibx_")


def build_wasm(src):
    wasm = src.with_suffix(".wasm")
    subprocess.run([os.environ["LASER"],"build",src,"--lean","--release","--target=wasm32",
                    "--wasm-ld-arg","-zstack-size=1048576","-o",wasm],check=True)
    return wasm


def main(name):
    staged = sys.argv[2:] == ["staged"]
    if staged:
        tests = Path("after").read_text()
        expected = tests.count("pub fn test_ibx_")
        assert expected
        program = Path("before").read_text() + source(name) + tests
    else:
        program, expected = joined(name, source(name))
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as temp:
        src = Path(temp) / "component.lsrk"
        src.write_text(program)
        # Run each sample against the same tests as the full replay. A Wasm
        # module runs in Node without installing a new executable for each fault.
        if not staged and name in ("web_events", "capsec_carriers", "actor"):
            proc = subprocess.run([os.environ["LASER"], "test", src, "--json"], stdout=subprocess.PIPE)
            result = json.loads(proc.stdout)
            import results
            results.complete(result,src)
            if proc.returncode or not result["ok"] or result["passed"] != expected:
                raise SystemExit(1)
            print(name, result["passed"], "tests")
        else:
            wasm = build_wasm(src)
            out = subprocess.check_output(["node","oracle/wasm.js",wasm], text=True)
            assert int(out.split()[-1]) == expected
            if name == "wire":
                subprocess.run(["node","oracle/wire_limit.js",wasm],check=True)
            if name == "payloads":
                subprocess.run(["node","oracle/label_rows.js",wasm],check=True)
            if name == "names":
                subprocess.run(["node","oracle/name_rows.js",wasm],check=True)
            if name == "strings":
                subprocess.run(["node","oracle/text_limit.js",wasm],check=True)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "strings")

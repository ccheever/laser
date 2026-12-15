"""Exercise ordered records and interpolation with the pinned consumer code."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import shlex
import subprocess
import sys

from bounded import bounded
from linker import prepare_linker
from mutate import mutations


def declarations(root, work):
    ledger = (root / "js/ibex/tests/sdk_matrix/ledger.rs").read_text()
    a = ledger.index("#[derive")
    b = ledger.index("impl Row {")
    apple = (root / "apple/tool/src/build/world.rs").read_text()
    template = apple.split("let manifest = toml::toml! {", 1)[1].split("\n    };", 1)[0]
    package = re.search(r'const TABLE_PACKAGE: &str = ("[^"]+");', apple)[1]
    assert template.count("TABLE_PACKAGE") == 1
    (work / "consumer.rs").write_text(ledger[a:b] + f'''
const PACKAGE:&str = {package};
const TEMPLATE:&str = r###"{template}"###;
#[allow(non_snake_case)]
fn apple(TABLE_PACKAGE:&str)->toml::Table {{
    toml::toml! {{ {template} }}
}}
''')


def check(base, info):
    work = base / "encoders"
    work.mkdir(exist_ok=True)
    prepare_linker(work)
    laser = os.environ["LASER"]
    rust = Path(os.environ["RUST_TREE"])
    bin_dir = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
    bindings = work / "reader.rs"
    os.environ.update(LIBDIR=str(work), BINDINGS=str(bindings))
    names = ["vendor/base/fields", "vendor/base/text", "vendor/base/number",
             "position", "reader", "diagnostic", "render", "projection", "encode"]
    parts = [Path(name + ".lsrk") for name in names]
    for p in parts:
        digest = hashlib.sha256(p.read_bytes()).hexdigest()
        assert info["sources"].setdefault(str(p), digest) == digest
    code = "\n".join(re.sub(r"(?m)^from .*\n", "", p.read_text()) for p in parts)
    source = work / "reader.lsrk"
    source.write_text(code)
    declarations(rust, work)
    proof = info["rung1"]["encoders"] = {}
    checks = info["rung2"]["encoders"] = {}

    def run(*args, rung=2, skip=None):
        cmd = shlex.join(map(str,args)).replace(str(base),"$WORK").replace(laser,"$LASER").replace(str(bin_dir),"$BIN")
        env = os.environ.copy()
        if skip:
            cmd = f"SKIP_K={skip} " + cmd
            env["SKIP_K"] = skip
        info[f"rung{rung}"]["commands"].append(cmd)
        print(cmd, flush=True)
        p = bounded(args, env=env, timeout=600, stdout=subprocess.PIPE, text=True,
                    stderr=subprocess.STDOUT if skip else None)
        if skip:
            assert p.returncode and "skipped "+skip in p.stdout and "panicked" in p.stdout
            return
        if p.returncode:
            print(p.stdout[-1000:])
            p.check_returncode()
        return p.stdout

    for target in ("native64", "wasm32"):
        result = json.loads(run(laser,"verify",source,"--lean","--target="+target,"--json",rung=1))
        assert result["ok"] and result["lean_certify_ok"]
        n = result["lean_approved_sites"]
        proof[target] = dict(approved=n, residual=result["lean_total_sites"]-n)
    build = run(laser,"build",source,"--target=native64","--lean","--release",
                "--emit-abi",work,"--static-lib",work/"libreader.a",rung=1)
    entries = ("base_toml_expand","base_toml_records")
    ffi = bindings.read_text()
    for name in entries:
        assert name+"  certify no_alloc (compiler checks passed)" in build
        pos = ffi.index("{",ffi.index("pub fn "+name+"("))+1
        ffi = ffi[:pos]+f'''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("SKIP_K").as_deref() == Ok("{name}")) {{
        eprintln!("skipped {name}");
        return Ok(-1);
    }}
''' + ffi[pos:]
    bindings.write_text(ffi)
    assert "base_toml_output_fits  certify no_alloc (compiler checks passed)" in build
    proof["additional_no_alloc"] = len(entries)+1
    run("cargo","rustc","--bin","encode","--release","--offline","--locked",
        "--manifest-path","oracle/Cargo.toml","--","-Lnative="+str(work),"-lstatic=reader")
    vectors = run(bin_dir/"encode","vectors")
    (work/"encodings.lsrk").write_text(vectors)
    assert vectors == Path("oracle/encodings.lsrk").read_text()
    tests = Path("oracle/encode_tests.lsrk").read_text()+"\n"+vectors
    tests += "\n"+Path("oracle/project_edges.lsrk").read_text()
    checks["sha256"] = hashlib.sha256(tests.encode()).hexdigest()
    imports = work/"imports"
    imports.mkdir(exist_ok=True)
    for part in parts:
        shutil.copy(part, imports)
    consumer = imports/"consumer.lsrk"
    consumer.write_text('from "encode.lsrk" import base_toml_records, base_toml_expand, base_toml_output_fits\n'
                        'from "reader.lsrk" import base_toml_sorted\n'
                        'from "render.lsrk" import base_toml_render\n'
                        'from "projection.lsrk" import base_toml_project\n'+tests)
    imported=json.loads(run(laser,"test",consumer,"--json"))
    assert imported["ok"] and imported["passed"]==tests.count("pub fn test_")
    checks["imports"]=imported["passed"]
    replay = work/"replay.lsrk"
    replay.write_text(code+"\n"+tests)
    result = json.loads(run(laser,"test",replay,"--json"))
    assert result["ok"] and result["passed"] == tests.count("pub fn test_")
    assert set(result["arms"]) == set(info["rung2"]["arms"])
    checks.update(tests=result["passed"],arms=result["arms"])
    run(laser,"build",replay,"--lean","--release","--target=wasm32","-o",work/"replay.wasm")
    checks["wasm_tests"] = int(run("node","oracle/wasm.js",work/"replay.wasm"))
    assert checks["wasm_tests"] == checks["tests"]
    checks["native"] = run(bin_dir/"encode","1000000").strip()
    print(checks["native"],flush=True)
    for name in entries:
        run(bin_dir/"encode","2",skip=name)
        info["rung2"]["bypasses"].append(name)
    info["rung2"]["commands"].append("$LASER test $WORK/encoders/mut_<seed>.lsrk --json (oracle/encode.tsv)")
    info["rung2"]["encode_mutations"] = mutations(laser,work,code,"\n"+tests,"encode")


if __name__ == "__main__":
    path = Path(sys.argv[1])
    evidence = json.loads(path.read_text())
    check(path.parent,evidence)
    path.write_text(json.dumps(evidence,indent=2)+"\n")

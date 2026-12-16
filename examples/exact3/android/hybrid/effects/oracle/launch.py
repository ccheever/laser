"""Link K launch providers under separate symbol prefixes in the scratch package."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parents[1]
VENDOR = HERE / "vendor/loader"
WORK = Path(os.environ["TMPDIR"]).resolve() / "effects-providers"


def build():
    sys.path.insert(0, str(VENDOR / "oracle"))
    from join import join
    from provider import source
    import values
    WORK.mkdir(exist_ok=True)
    snapshot = sorted((HERE.parents[2] / "base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
    for base in (VENDOR / "vendor/base").glob("*.lsrk"):
        assert base.read_bytes() == (snapshot/base.name).read_bytes(), base
        print("loader", base.name, "matches", snapshot.name, flush=True)
    stats = {}
    for name, manifest in [("loader", "modules"), ("launch", "launch_modules"), ("provider", None), ("values", None)]:
        body = (values.source() if name=="values" else source()) if not manifest else join(Path(manifest).read_text().split()).expandtabs(2)
        src = WORK / (name+".lsrk")
        src.write_text(body)
        key = hashlib.sha256((os.environ["K_PIN"]+body).encode()).hexdigest()
        ledger = WORK/(name+".json")
        lib = WORK/("lib"+name+".a")
        wasm = WORK/(name+".wasm")
        if ledger.exists() and all(p.exists() for p in (lib,wasm,src.with_suffix(".rs"))):
            info = json.loads(ledger.read_text())
            if info["key"] == key:
                stats[name] = info
                continue
        info = {"key":key}
        for target in ["native64", "wasm32"]:
            cmd = [os.environ["LASER"],"build",src.name,"--release","--lean","--target="+target,"--json"]
            if target == "native64":
                cmd.extend(["--symbol-prefix","ah_"+name+"_","--emit-abi","."])
            else:
                cmd.extend(["-o",wasm.name])
            print("+", *cmd[1:], flush=True)
            result = subprocess.run(cmd,cwd=WORK,stdout=subprocess.PIPE,text=True)
            if result.returncode:
                raise RuntimeError(result.stdout[-2000:])
            data = json.loads(result.stdout)
            a = data["lean_approved"]
            info[target] = dict(approved=a,residual=data["lean_total"]-a,command=" ".join(cmd[1:]))
        subprocess.run(["clang","-std=c11","-O3","-ffp-contract=off","-c",name+".c","-o",name+".o"],cwd=WORK,check=True)
        subprocess.run(["ar","rcs",lib.name,name+".o"],cwd=WORK,check=True)
        ledger.write_text(json.dumps(info))
        stats[name] = info
    (WORK/"providers.json").write_text(json.dumps(stats))


def attach(pkg):
    from provider import install
    tree = pkg.parents[1]
    assert (tree/"plan").is_symlink()
    install(Path(os.environ["RUST_TREE"]).resolve(),tree)
    src = pkg/"src"
    with (src/"lib.rs").open("a") as out:
        for unit, name in [("loader","k"),("provider","provider_k"),("launch","path_k"),("values","values_k")]:
            out.write(f'\n#[allow(unsafe_code, unused_imports)] mod {name} {{include!(concat!(env!("TMPDIR"),"/effects-providers/{unit}.rs"));}}\n')
        out.write("mod ah_launch;\n")
    with (pkg/"build.rs").open("a") as out:
        out.write("""
fn ah_launch_link() {
    let path=std::env::var("TMPDIR").unwrap();
    println!("cargo:rustc-link-search=native={path}/effects-providers");
    for name in ["provider", "loader", "launch", "values"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={path}/effects-providers/lib{name}.a");
    }
}
""")
    script = pkg/"build.rs"
    script.write_text(script.read_text().replace("fn main() {","fn main() {\n    ah_launch_link();"))
    carrier = VENDOR/"oracle/adapter"
    for part in ["projection.rs", "rows.rs"]:
        (src/part).write_bytes((carrier/part).read_bytes())
    # Bare launch_urls resolves the supplied URL unchanged. launch_requests
    # follows loader::requests, which strips an absolute origin first.
    rust = (carrier/"launch.rs").read_text()
    rust = rust.replace("use crate::{path_k::*, Request};","use crate::path_k::*;\nuse exact_loader::Request;")
    rust = rust.replace("url: &str, manifest: bool","url: &str, bare: bool").replace("begin(bytes, manifest,", "begin(bytes, false,")
    rust = rust.replace("let path = if at ==", "let path = if bare { url } else if at ==")
    rust = rust.replace("size.checked_mul(2).filter(|n| u32::try_from(*n).is_ok())?", "size.checked_add(size.min(u32::MAX as usize - size)).filter(|n| *n > size)?")
    (src/"ah_launch.rs").write_text(rust)


if __name__ == "__main__":
    os.chdir(VENDOR)
    build()
    if sys.argv[1:]:
        attach(Path(sys.argv[1]).resolve())

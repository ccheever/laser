"""Use the lead's shared K records, operations and immutable snapshot owner."""
from pathlib import Path
import sys
from pages import install_pages

sys.path.insert(0, str(Path("..").resolve()))
from session.oracle.source import live_owner
from session.oracle.adapter.overlay import replace
from session.oracle.adapter.live_overlay import install_snapshot

OWNERS = [("live", "CpLiveStore", "cpl_", live_owner)]


def build_owners(work, run, laser):
    provider=work/"provider"
    provider.mkdir(exist_ok=True)
    for path in [Path("../types.lsrk"), *Path("../shared").glob("*.lsrk")]:
        (provider/path.name).write_bytes(path.read_bytes())
    for module in ("live",):
        path=f"provider/{module}_tests.lsrk"
        run(2,laser,"test",path,expected=(work/path).read_text().count("pub fn test_"))
    for name, owner, prefix, source in OWNERS:
        (work/f"{name}.lsrk").write_text(source())
        run(1, laser, "build", f"{name}.lsrk", "--release", "--lean", "--owner", owner,
            "--symbol-prefix", prefix, "--emit-abi", "abi", "--static-lib", f"abi/lib{name}.a")


def install(root):
    install_snapshot(root, replace)
    install_pages(root)


def link(script, abi, probe):
    # Only the probe binding logs returns. Neither stock nor the final
    # integration run receives that instrumentation.
    lines = []
    for name, *_ in OWNERS:
        binding = name
        if probe:
            body = (abi/f"{name}.rs").read_text()
            marker = "        Ok(pair as u32)"
            assert body.count(marker)==1
            body = body.replace(marker, f'        eprintln!("KCALL cp_{name}_op_{{arg_op}}");\n'+marker)
            binding = name+"_probe"
            (abi/f"{binding}.rs").write_text(body)
        lines.append(f'''    println!("cargo:rustc-link-lib=static={name}");
    println!("cargo:rerun-if-changed={{}}/lib{name}.a", env!("CLOCK_ABI"));
    println!("cargo:rerun-if-changed={{}}/{binding}.rs", env!("CLOCK_ABI"));
    std::fs::copy(concat!(env!("CLOCK_ABI"),"/{binding}.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("{name}.rs")).unwrap();''')
    return script.replace("fn main() {", "fn main() {\n"+"\n".join(lines))

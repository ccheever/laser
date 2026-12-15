"""Mount the upstream regions table in the disposable integration tree."""
from pathlib import Path

PROVIDER = Path("vendor/engine/core-regions/oracle/adapter").resolve()


def source():
    from session.oracle.source import mounted_regions
    base = Path("vendor/base/004/text.lsrk").read_text()
    utf8 = base[base.index("pub fn base_scalar("):base.index("// Case data")]
    return utf8 + base.split("@export_abi")[1] + "\n" + mounted_regions()


def build(work, run, laser):
    (work / "regions.lsrk").write_text(source())
    run(1, laser, "build", "regions.lsrk", "--release", "--lean", "--symbol-prefix", "cpr_",
        "--emit-abi", "regions_abi", "--static-lib", "regions_abi/libregions.a")
    # Upstream uses gen as a parameter. It is reserved in Rust 2024.
    run(1, "rustc", "--edition=2021", "--crate-name", "regions_k", "--crate-type", "rlib",
        "regions_abi/regions.rs", "-L", "regions_abi", "-lstatic=regions",
        "-o", "regions_abi/libregions_k.rlib")


def install(dest):
    path = dest / "engine/core-regions/src/mounted.rs"
    text = path.read_text()
    provider = (PROVIDER / "mounted.rs").read_text()
    start = "    pub fn mount("
    before, _, _ = text.partition(start)
    source = provider[provider.index(start):]
    assert text.count(start) == provider.count(start) == 1
    assert source.count("crate::count32(params.len())") == 1
    # Only the argument cursor needs narrowing in this provider fragment.
    source = source.replace("crate::count32(params.len())",
                            "u32::try_from(params.len()).map_err(|_| Trap::ValueTooLarge { pc: 0 })")
    table = "BTreeMap<SlotId, (NodesId, Option<StrId>)>"
    assert before.count(table) == 1
    before = before.replace("use alloc::collections::BTreeMap;\n", "").replace(table, "Vec<u64>")
    path.write_text(before + source + "\n" + text[text.index("/// Decode only"):])


def configure(env, abi):
    binding = str(abi / "libregions_k.rlib")
    env.update(REGIONS_RLIB=binding, RUSTC_WORKSPACE_WRAPPER=str(PROVIDER / "compiler.py"))
    flags = ["-Ldependency=" + str(abi), "--extern=regions_k=" + binding]
    if env.get("CARGO_ENCODED_RUSTDOCFLAGS"):
        flags.insert(0, env["CARGO_ENCODED_RUSTDOCFLAGS"])
    env["CARGO_ENCODED_RUSTDOCFLAGS"] = "\x1f".join(flags)

"""Use the upstream HostPublication in the disposable core dependency."""
from pathlib import Path

PROVIDER = Path("vendor/engine/core/scene").resolve()


def source():
    types = (PROVIDER.parent / "types.lsrk").read_text()
    constants = [line for line in types.splitlines()
                 if line.startswith(("const CORE_OUT_OF_BOUNDS:", "const CORE_STALE_BASE:"))]
    assert len(constants) == 2
    provider = (PROVIDER / "host.lsrk").read_text()
    receipts = Path("session/receipts.lsrk").read_text()
    return "\n".join([*constants, provider, receipts.replace("pub fn ", "@export_abi\npub fn ")])


def build(work, run, laser):
    (work / "host.lsrk").write_text(source())
    run(1, laser, "build", "host.lsrk", "--release", "--lean", "--symbol-prefix", "cph_",
        "--emit-abi", "host_abi", "--static-lib", "host_abi/libhost.a")
    run(1, "rustc", "--edition=2021", "--crate-name", "core_k", "--crate-type", "rlib",
        "host_abi/host.rs", "-L", "host_abi", "-lstatic=host",
        "-o", "regions_abi/libcore_k.rlib")


def install(dest):
    # Keep the upstream owner and public view. Replace the two
    # callbacks forwarded by Session with the session continuations.
    provider = (PROVIDER / "oracle/adapter/scene_delta_host.rs").read_text()
    prefix, loans = provider.split("    pub fn taken(")
    assert loans.count("    pub fn ") == 1 and "    pub fn settle(" in loans
    bridge = Path("oracle/adapter/receipt_bridge.rs").read_text()
    (dest / "engine/core/src/scene_delta_host.rs").write_text(prefix + bridge)


def configure(env, abi):
    binding = str(abi / "libcore_k.rlib")
    env.update(CP_HOST_RLIB=binding, CP_REGIONS_COMPILER=env["RUSTC_WORKSPACE_WRAPPER"],
               RUSTC_WORKSPACE_WRAPPER=str(Path("oracle/adapter/host_compiler.py").resolve()))
    env["CARGO_ENCODED_RUSTDOCFLAGS"] += "\x1f--extern=core_k=" + binding

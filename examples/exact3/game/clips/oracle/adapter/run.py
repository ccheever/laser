"""Use a scratch checkout and change only the explicitly listed production bodies."""
import shutil
workspace=out/"integrated"
assert (root/"game/Cargo.lock").exists() and root not in workspace.parents
shutil.copytree(root, workspace, symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
src=workspace/"game"/crate/"src"
def replace_body(file, signature, body):
    path=src/(file+".rs")
    s=path.read_text()
    assert s.count(signature)==1,signature
    start=s.index("{",s.index(signature))+1
    level=1
    for i in range(start,len(s)):
        level+=(s[i]=="{")-(s[i]=="}")
        if not level: break
    assert level==0
    path.write_text(s[:start]+"\n"+body+"\n"+s[i:])
# Keep the reference crate's forbid(unsafe_code). Generated FFI lives
# in a separate private package in the disposable workspace.
bridge=workspace/"game/laser-lane"
bridge.mkdir()
(bridge/"Cargo.toml").write_text("""[package]
name = "laser-lane"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
(bridge/"lib.rs").write_text('#[link(name="'+prefix+'", kind="static")] extern "C" {}\ninclude!(env!("LANE_ABI"));\n')
manifest=src.parent/"Cargo.toml"
manifest.write_text(manifest.read_text().replace("[dependencies]",'[dependencies]\nlaser-lane = { path = "../laser-lane" }'))
lock=workspace/"game/Cargo.lock"
needle='name = "'+package+'"\nversion = "0.1.0"\ndependencies = ['
s=lock.read_text()
assert needle in s
lock.write_text(s.replace(needle,needle+'\n "laser-lane",')+'\n[[package]]\nname = "laser-lane"\nversion = "0.1.0"\n')
with (src/"lib.rs").open("a") as f:
    f.write("\nuse laser_lane;\n")
exec((here/"oracle/adapter/bodies.py").read_text())
exec((here/"oracle/adapter/dispatch.py").read_text())
check_readers(src)
# Recreate the audited fallback in an isolated copy. Public curves and
# their tests still use K, but neither internal source was redirected.
fallback=out/"rust-readers"
fallback.mkdir()
for name in ("clip.rs","interpolation.rs"):
    shutil.copyfile(game/crate/"src"/name,fallback/name)
try:
    check_readers(fallback)
except RuntimeError as refusal:
    evidence["reader_control"]=dict(refused=True,reason=str(refusal))
else:
    raise RuntimeError("internal Rust interpolation escaped the adapter gate")
packages=[package,*dependents]
print("Stock suites",flush=True)
controls={name:cargo_suite(name,game) for name in packages}
evidence["stock"]=controls[package]
evidence["stock_dependencies"]={name:controls[name] for name in dependents}
os.environ["CARGO_TARGET_DIR"]=str(out/"adapter-target")
os.environ["RUSTFLAGS"]="-Lnative="+str(out)
print("Integrated suites",flush=True)
integration={name:cargo_suite(name,workspace/"game") for name in packages}
evidence["adapter"]=integration
evidence["adapter_code"]=max(r["code"] for r in integration.values())
evidence["comparison"]=compare_suites(controls,integration)
if evidence["comparison"]["passed"]:
    evidence["comparison"]["controls_refused"]=verify_comparator(controls)
print("Stock comparison",evidence["comparison"],flush=True)
rotation=next(row for row in vectors.splitlines() if row.startswith("rotations "))
(src/"audit_rotations.bin").write_bytes(bytes.fromhex(rotation.split()[2]))
(src/"audit_rotations.rs").write_text((here/"oracle/rotations.rs").read_text().replace("use exact_game_clips::","use crate::"))
exec((here/"oracle/adapter/bypass.py").read_text())

# The unmodified upstream suite accepted two sweeps. Exercise the same
# public blend entry on the extra Rust cases, with and without that edit.
target="audit_probe::rotation_words_match_stock"
def rotation_test(allow=False):
    return run("cargo","test","--lib","--locked","--offline","-p",package,
               target,"--","--exact",cwd=workspace/"game",allow=allow)
assert "1 passed" in rotation_test().stdout
fault=out/"reduced"
fault.mkdir()
assert source.count("for sweep in 0..<6:")==1
(fault/"gcx.lsrk").write_text(source.replace("for sweep in 0..<6:","for sweep in 0..<2:"))
run(laser,"build",fault/"gcx.lsrk","--release","--lean","--target=native64","--emit-abi","abi",cwd=fault)
run(os.environ.get("CC","clang"),"-O3","-std=c11","-ffp-contract=off","-c",fault/"abi/gcx.c","-o",fault/"native.o")
run(os.environ.get("AR","ar"),"rcs",fault/"libgcx.a",fault/"native.o")
# The generated bridge packages its static library in the Rust rlib.
# Rebuild only that package and the test binary against the mutant.
shutil.copyfile(fault/"libgcx.a",out/"libgcx.a")
with (bridge/"lib.rs").open("a") as f:
    f.write("\n// Repack the two-sweep object.\n")
failed=rotation_test(allow=True)
assert failed.returncode and target+" ... FAILED" in failed.stdout and "assertion" in failed.stdout
evidence["integrated_sweep_mutation"]=dict(test=target,refused=True)

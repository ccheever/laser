"""Stage disposable workspaces, never modifying the reference checkout."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil


def test_count(log):
    matches = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", log)
    assert matches
    return {key: sum(map(int, group))
            for key, group in zip(("passed","failed","ignored"), zip(*matches))}


def names(text):
    cases = sorted(re.findall(r"^test (.+?) \.\.\. (?:ok|ignored.*)$",text,re.M))
    counts = test_count(text)
    assert len(cases)==counts["passed"]+counts["ignored"]
    return cases


def adapters(tree):
    installed = []
    for f in sorted(Path("oracle/adapter").glob("*.rs")):
        shutil.copyfile(f, tree/"vulkan/src"/f.name)
        installed.append(f.name)
    # Keep the exact data declarations and the complete inline test module.
    profile = tree/"vulkan/src/profile.rs"
    original = profile.read_text()
    profile.write_text(original[:original.index("impl Path {")].replace("{Capabilities, Capability}", "Capabilities")
                       +original[original.index("/// The API and optional operations"):original.index("impl Profile {")]
                       +Path("oracle/adapter/profile.in").read_text()+"\n"
                       +original[original.index("#[derive(Default)]"):])
    installed.append(profile.name)
    with (tree/"vulkan/src/preflight.rs").open("a") as f:
        f.write(Path("oracle/adapter/bound.in").read_text())
    return installed


def bridge(s, run):
    # Keep generated unsafe FFI out of the tests' forbid(unsafe_code) scope.
    # Observe only successful wrapper returns, leaving their arguments and results intact.
    entries = []
    def instrument(path):
        lines = []
        entry = None
        for line in (s/path).read_text().splitlines(keepends=True):
            m = re.match(r"\s*pub fn (gv_\w+|r#\w+)\(", line)
            if m:
                entry = m[1].replace("r#", "slots_")
                assert line.rstrip().endswith("{")
                lines.append(line)
                lines.append(f"""
        static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *SKIP.get_or_init(|| std::env::var("GV_BYPASS").as_deref()==Ok("{entry}")) {{
            return Ok(Default::default())
        }}
""")
                continue
            if entry and line.strip().startswith("Ok("):
                lines.append(f'crate::observed({len(entries)}, "{entry}");\n')
                entries.append(entry)
                entry = None
            lines.append(line)
        return "".join(lines)
    src = Path("oracle/adapter/observe.in").read_text()+instrument("abi/gv.rs")
    src += "\npub mod slot {\n"+instrument("slotabi/gvslots.rs")+"\n}\n"
    assert len(set(entries))==len(entries)==13, entries
    (s/"bridge.rs").write_text(src)
    digest = hashlib.sha256(src.encode()+(s/"libgv.a").read_bytes()+(s/"libgvslots.a").read_bytes()).hexdigest()[:16]
    lib = s/f"libgv_bridge-{digest}.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","gv_bridge",s/"bridge.rs",
         "-L",f"native={s}","-l","static=gv","-l","static=gvslots","-o",lib],"bridge.log")
    return lib, sorted(entries)


def calls(path):
    events = sorted(set(line.split("\t")[1] for line in path.read_text().splitlines()))
    threads = sorted(set(line.split("\t")[0] for line in path.read_text().splitlines()))
    return dict(entries=events, threads=threads)


def android(s, run, gpu, tree):
    # Cross-target Rust interface check. This does not link or execute a driver.
    target = "aarch64-linux-android"
    if not shutil.which("rustup") or target not in run(["rustup","target","list","--installed"],"targets.log").split():
        return "target unavailable"
    meta = s/"libgv_bridge.rmeta"
    run(["rustc","--target",target,"--edition=2024","--crate-type=rlib","--crate-name","gv_bridge",
         "--emit=metadata",s/"bridge.rs","-o",meta],"cross-bridge.log")
    env = {**os.environ,"CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS":f"--extern=gv_bridge={meta} -Ldependency={meta.parent}"}
    args = ["cargo","check","--offline","--locked","-p","exact-gpu-vulkan","--target",target,
            "--features","frame-pacing,runtime-creation,borrowed-presentation","--manifest-path"]
    run([*args,gpu/"Cargo.toml"],"cross-stock.log")
    run([*args,tree/"Cargo.toml"],"cross-overlay.log",env=env)
    cargo = ["cargo","check","--offline","--locked","--target",target]
    upstream = {}
    for label,workspace,variables in [("stock",gpu,os.environ),("overlay",tree,env)]:
        game = ["--manifest-path",workspace.parent/"game/Cargo.toml"]
        run([*cargo,*game,"-p","exact-game-android","--lib"],f"{label}-host.log",env=variables)
        run([*cargo,*game,"-p","exact-game-android-surface-ffi","--tests"],
            f"{label}-surface.log",env=variables)
        # Keep these failures visible, including any additional adapter-only failure.
        surface = run([*args,workspace/"Cargo.toml","--features","surface-tests"],
                      f"{label}-surface-tests.log",env=variables,diagnostic=True)
        android_tests = run([*cargo,*game,"-p","exact-game-android","--tests","--keep-going"],
                            f"{label}-android-tests.log",env=variables,diagnostic=True)
        upstream[label] = dict(surface_tests=surface,android_tests=android_tests)
    assert upstream["stock"]==upstream["overlay"],upstream
    return dict(target=target,executed=False,production="stock and overlay passed",
                dependents=["exact-game-android --lib","exact-game-android-surface-ffi --tests"],
                cross_target_diagnostics=upstream)


def integrate(s, run):
    rust = Path(os.environ["RUST_TREE"]).resolve()
    gpu = rust/"gpu"
    folder = s/"overlay"
    tree = folder/"gpu"
    if folder.exists():
        shutil.rmtree(folder)
    linux = platform.system()=="Linux"
    ignore = shutil.ignore_patterns("target",".git")
    # The game workspace also has sibling workspace members outside game/.
    shutil.copytree(rust,folder,ignore=ignore)
    installed = adapters(tree)
    lib, entries = bridge(s,run)
    flags = f"--extern=gv_bridge={lib} -Ldependency={lib.parent}"
    env = {**os.environ,"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags,"CARGO_TARGET_DIR":str(s/"overlay-target")}
    def pair(package, before, after, label):
        args = ["cargo","test","--offline","--locked","--no-fail-fast","-p",package,"--manifest-path"]
        trace = s/(label+".calls")
        trace.unlink(missing_ok=True)
        stock = run([*args,before/"Cargo.toml"],label+"-stock.log")
        log = run([*args,after/"Cargo.toml"],label+"-overlay.log",env={**env,"GV_OBSERVE":str(trace)})
        assert names(stock)==names(log) and test_count(stock)==test_count(log)
        assert test_count(log)["passed"]>0
        return dict(stock=test_count(stock),overlay=test_count(log),observed=calls(trace))
    crate = pair("exact-gpu-vulkan",gpu,tree,"crate")
    assert "timing::tests::the_eleventh_picture_evicts_the_oldest" in crate["observed"]["threads"]
    dependent = "not run, gpu-census uses Vulkan only on Linux"
    if linux:
        dependent = pair("exact-gpu-census",rust/"game",folder/"game","census")
        assert "gv_profile_select" in dependent["observed"]["entries"]
    cross = android(s,run,gpu,tree)
    tests = tree/"vulkan/tests"
    for filename in ("gv_core.rs","gv_time.rs","gv_profile.rs"):
        shutil.copyfile(s/"reference/vulkan/tests"/filename,tests/filename)
    path = s/"integration-vectors"
    trace = s/"adapter.calls"
    trace.unlink(missing_ok=True)
    result = run(["cargo","test","--offline","--locked","-p","exact-gpu-vulkan","--manifest-path",
                  tree/"Cargo.toml","--test","gv_core","--features","surface-tests"],
                 "adapter-tests.log",env={**env,"GV_VECTORS":str(path),"GV_OBSERVE":str(trace)})
    assert path.read_bytes()==Path("oracle/vectors").read_bytes()
    assert names(result)==names((s/"harvest.log").read_text())
    observed = calls(trace)
    assert observed["entries"]==entries
    # Ask Cargo for the binary. Do not assume a target directory layout.
    listing=run(["cargo","test","--offline","--locked","-p","exact-gpu-vulkan","--manifest-path",
                 tree/"Cargo.toml","--test","gv_core","--features","surface-tests","--no-run",
                 "--message-format=json"],"adapter-path.log",env=env)
    binaries=[e["executable"] for line in listing.splitlines() if line.startswith("{")
              and (e:=json.loads(line)).get("executable") and e.get("target",{}).get("name")=="gv_core"]
    assert len(binaries)==1
    refused={}
    for name in entries:
        target=s/("skip-"+name+".vectors")
        target.unlink(missing_ok=True)
        outcome=run([binaries[0],"--test-threads=1"],"skip-"+name+".log",allowed=(0,101),timeout=30,
                    env={**env,"GV_VECTORS":str(target),"GV_BYPASS":name})
        if "test result: FAILED." in outcome:
            refused[name]="failed assertion"
        else:
            assert names(outcome)==names(result)
            assert target.read_bytes()!=path.read_bytes(), f"undetected early return in {name}"
            refused[name]="differing vectors"
    return dict(**crate,adapter_tests=test_count(result),supplement_calls=observed,early_returns_refused=refused,
                adapters=installed,dependent=dependent,android=cross,rung3=False)

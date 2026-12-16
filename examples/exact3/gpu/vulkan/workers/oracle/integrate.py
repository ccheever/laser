"""A clean five-file overlay. Preserve every test and report failed tests verbatim."""
import os
from pathlib import Path
import platform
import re
import shutil


def stage(s):
    out = s/"integrated"
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(os.environ["RUST_TREE"],out,ignore=shutil.ignore_patterns("target",".git"))
    src = out/"gpu/vulkan/src"
    for name in ("kept","thread_join","resources/warm","ffi/pipelines"):
        shutil.copyfile(Path("oracle/adapter")/(Path(name).name+".rs"),src/(name+".rs"))
    cache = src/"cache.rs"
    old = cache.read_text()
    report = old[old.index("#[derive(Clone, Debug"):old.index("impl PipelineCacheReport")]
    cache.write_text(Path("oracle/adapter/cache.in").read_text()+"\n"+report+old[old.index("#[cfg(test)]\n#[path"):])
    return out


def suite(s,run,commands):
    programs = (
        ("crate","gpu","exact-gpu-vulkan",[],[]),
        ("corpus","gpu","exact-gpu-vulkan",["--features","corpus","--lib"],["corpus::pool_tests::","corpus::launch_tests::"]),
        ("dependent","game","exact-gpu-census",[],[]),
        ("parity","game","exact-gpu-census",["--test","census"],["--ignored","--exact","game_shader_parity"]),
    )
    if platform.system()!="Linux":
        # The crate-level cfg excludes Darwin. The census uses a different
        # backend there, so Cargo success would not establish Vulkan coverage.
        reason=f"{platform.system()}: Linux Vulkan integration unavailable"
        skipped={}
        for kind,_,package,_,_ in programs:
            for side in ("stock","overlay"):
                print(f"NOT RUN: {kind}-{side} ({package}) — {reason}",flush=True)
                skipped.setdefault(kind,{})[side]=dict(status="not_run",passed=False,reason=reason)
        return dict(blocked=reason,**skipped)
    rust = Path(os.environ["RUST_TREE"]).resolve()
    tree = stage(s)
    stats = {}
    paired = {}
    # Stay in one checkout for both census invocations. Switching roots
    # invalidates Cargo's workspace artifacts even with the same lock.
    for side,base in (("stock",rust),("overlay",tree)):
        for kind,workspace,package,more,filters in programs:
            label = kind+"-"+side
            env = dict(os.environ)
            trace = s/(label+".calls")
            trace.unlink(missing_ok=True)
            if side=="overlay":
                env.update(RUSTC_WRAPPER=str(Path("oracle/rustc.py").resolve()),
                           RUSTDOCFLAGS=f"--extern worker_bridge={s}/libworker_bridge.rlib -Ldependency={s}",
                           GV_OBSERVE=str(trace))
            args = ["cargo","test","--release","--offline","--locked","--no-fail-fast",
                    "--manifest-path",base/workspace/"Cargo.toml","-p",package,*more,
                    "--","--test-threads=1",*filters]
            run(args,label+".log",allowed=(0,101),env=env)
            raw = (s/(label+".log")).read_text()
            counts = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",raw)
            entries = sorted({line.split("\t")[-1] for line in trace.read_text().splitlines()}) if trace.exists() else []
            cases = sorted(re.findall(r"^test (\S+).*? \.\.\. (ok|FAILED|ignored)",raw,re.M))
            result = dict(exit=commands[-1]["exit"],passed=sum(int(r[0]) for r in counts),
                          failed=sum(int(r[1]) for r in counts),ignored=sum(int(r[2]) for r in counts),
                          calls=entries)
            if result["exit"]:
                expected={"crate":1,"corpus":0,"parity":1}
                if result["failed"]!=expected.get(kind) or "error[E" in raw:
                    raise RuntimeError(label+"\n"+raw[-2000:])
                diagnostic = [l.strip() for l in raw.splitlines() if "ERROR_LAYER_NOT_PRESENT" in l
                              or "EXACT_SPIRV_VAL" in l and "cargo:" not in l or "cannot run spirv-val" in l
                              or "ERROR_INCOMPATIBLE_DRIVER" in l]
                if not diagnostic:
                    raise RuntimeError(label+"\n"+raw[-2000:])
                result["diagnostic"]=diagnostic
            elif not result["passed"]:
                raise RuntimeError(label+" ran no tests")
            stats.setdefault(kind,{})[side]=result
            print(label,result,flush=True)
            paired.setdefault(kind,[]).append((cases,counts,result["exit"],result.get("diagnostic")))
    for kind,(stock,overlay) in paired.items():
        assert stock==overlay,kind
    assert {"gv_workers_step","gv_join_step","gv_cache_open"}<=set(stats["crate"]["overlay"]["calls"])
    return stats

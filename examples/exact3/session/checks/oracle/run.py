"""Generate replay from a stock Cargo example, or use the frozen vectors alone."""
import hashlib
import secrets
from contextlib import contextmanager
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
sys.path.append(str(Path(__file__).resolve().parents[2]/"oracle"))
from replay_result import complete
sys.dont_write_bytecode=True

root = Path.cwd()
laser = os.environ["LASER"]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
dest = Path(tempfile.mkdtemp(prefix="session_", dir=target))
tree = dest/"workspace" if sys.argv[1:]==["bench"] else target/"session_checks"
os.environ.update(TMPDIR=str(dest), CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0",
                  CARGO_NET_OFFLINE="true")
os.environ.pop("RUST_TEST_THREADS",None)
mode = sys.argv[1] if len(sys.argv)>1 else "all"
frozen = Path("oracle/vectors.jsonl")
version=subprocess.check_output([laser,"--version"],text=True).strip()
pin=re.search(r"git=([0-9a-f]{40})",version)[1]
assert pin==os.environ["K_PIN"],version
report = dict(compiler=version,host=platform.platform(), rust_pin=os.environ["EXACT3_PIN"],
              compiler_pin=pin, rustc=subprocess.check_output(
                  ["rustc","--version"],text=True).strip())
phase = "rung1"


def run(*args, cwd=root, expect=True, section_key=None):
    section=report.setdefault(section_key or phase, {})
    line=shlex.join([str(x) for x in args]).replace(laser,"$LASER")
    line=line.replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    section.setdefault("commands",[]).append(line)
    print(line,flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if expect and p.returncode:
        print((p.stdout+p.stderr)[-3500:],file=sys.stderr)
        raise RuntimeError(line)
    return p


def cargo(action,*args):
    return run("cargo",action,"--offline","--locked",*args,cwd=tree)


from render import replay


def check(source, tests):
    suite=dest/"replay.lsrk"
    suite.write_text(source+'\n'+tests)
    stats=complete(json.loads(run(laser,"test",suite,"--json").stdout),suite)
    count=tests.count("pub fn test_")
    assert stats["ok"] and stats["passed"]==count
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(count, "passed in each of", stats["arms"],flush=True)
    return suite,stats


@contextmanager
def socket_dir():
    # On Darwin the temporary claim adds up to 44 bytes to TMPDIR.
    # Leave enough room for both the digest and the pid.nanoseconds.
    for _ in range(256):
        path=target.parent/secrets.token_hex(1)
        try:
            path.mkdir(mode=0o700)
        except FileExistsError:
            continue
        try:
            yield str(path)
        finally:
            shutil.rmtree(path)
        return
    raise RuntimeError("no free short scratch directory")


def main():
    global phase
    from stage import stage
    source=stage(dest,mode,report)
    impl=dest/"session.lsrk"
    impl.write_text(source)
    if mode=="replay":
        from extensions import additions, case
        check(source,replay()+''.join('\n'+case(name).read_text() for name in additions()))
        return
    for arch in ("native64","wasm32"):
        v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json").stdout)
        assert v["ok"] and v["lean_certify_ok"]
        a=v["lean_approved_sites"]
        report[phase][arch]=dict(approved=a,residual=v["lean_total_sites"]-a)
    run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libsession.a")
    run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"session.wasm")
    phase="rung2"
    if mode not in ("k-only","replay"):
        ref=Path(os.environ["RUST_TREE"]).resolve()
        if mode=="bench":
            # Build only the two reference modules. Cargo writes a new
            # workspace manifest and lock in scratch. All members are read-only.
            tree.mkdir()
            for f in ref.iterdir():
                if f.name in (".git","target","ses_bench"):
                    continue
                if f.name in ("Cargo.toml","Cargo.lock"):
                    shutil.copyfile(f,tree/f.name)
                else:
                    (tree/f.name).symlink_to(f,target_is_directory=f.is_dir())
            from timing import baseline
            phase="bench"
            result=baseline(run,cargo,tree,target,dest)
            report[phase].update(result)
            Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
            return
        if tree.exists():
            shutil.rmtree(tree)
        if sys.platform=="darwin" and not (ref/".git").exists() and not (ref/"target").exists():
            subprocess.run(["cp","-cR",ref,tree],check=True)
        else:
            shutil.copytree(ref,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        examples=tree/"session/examples"
        examples.mkdir(exist_ok=True)
        shutil.copyfile("oracle/reference.rs",examples/"ses_reference.rs")
        for name in ("traces.rs","pack.rs","requests.rs"):
            shutil.copyfile(Path("oracle")/name,examples/name)
        actual=cargo("run","--quiet","-p","exact-session","--example","ses_reference").stdout
        assert actual==frozen.read_text(),"reference vectors changed"
        print(len(actual.splitlines()),"vectors matched Rust",flush=True)
        os.environ["SES_BINDINGS"]=str(dest/"session.rs")
        shutil.copyfile("oracle/adapter/scalars.rs",examples/"encoded.rs")
        shutil.copyfile("oracle/compare.rs",examples/"ses_compare.rs")
        cargo("rustc","-p","exact-session","--example","ses_compare","--",
              "-Copt-level=3",f"-Lnative={dest}","-lstatic=session")
        output=run(target/"debug/examples/ses_compare").stdout
        scalars,n,*totals=map(int,output.split())
        assert len(totals)==6 and n>=1_000_000 and min(totals)>0 and scalars>0
        assert sum(totals[:3])==sum(totals[3:])==n
        report[phase].update(unicode_scalars=scalars,generated_per_entry=n,
            parse_valid_invalid_unsupported=totals[:3],mismatch_match_error=totals[3:])
        print("Unicode, generated and results",output,flush=True)
        from skip import probe
        skipped,replaced,substituted,faults,floats=probe(cargo,run,tree,target,dest)
        report[phase].update(adapter_skips_rejected=skipped,adapter_answers_rejected=replaced,
                            adapter_stock_rejected=substituted,generated_faults=faults,binary64=floats)
        for name in ("ses_reference.rs","traces.rs","requests.rs","pack.rs","encoded.rs","ses_compare.rs"):
            (examples/name).unlink()
    from extensions import additions, case
    tests=replay()
    extra="".join("\n"+case(name).read_text() for name in additions())
    suite,stats=check(source,tests+extra)
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"suite.wasm")
    n=int(run("node","oracle/wasm.js",dest/"suite.wasm").stdout)
    assert n==stats["passed"]
    report[phase].update(wasm=n, passed=n, arms=stats["arms"],
        vectors=len(frozen.read_text().splitlines()), sha256=hashlib.sha256(frozen.read_bytes()).hexdigest())
    if mode=="k-only":
        print(json.dumps(report,indent=2))
        return
    from mutate import targeted
    targeted(laser,dest,source,tests,run,report[phase],complete)
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    from adapter import integrated
    # The reference adds a digest, pid and timestamp to the socket basename.
    with socket_dir() as short:
        os.environ["TMPDIR"]=short
        phase="stock"
        stock_ok=integrated(run,tree,dest,report.setdefault(phase,{}),stock=True)
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        phase="rung3"
        ok=integrated(run,tree,dest,report.setdefault(phase,{}))
        for package in ("exact-session","exact-session-verify","exact-session-host-engine"):
            if package in report[phase] and package in report["stock"]:
                a=Counter(report["stock"][package]["cases_failed"])
                b=Counter(report[phase][package]["cases_failed"])
                report[phase][package]["only_with_k"]=sorted((b-a).elements())
                report[phase][package]["only_in_stock"]=sorted((a-b).elements())
        report[phase]["ok"]=ok
        report["stock"]["ok"]=stock_ok
        packages=("exact-session","exact-session-verify","exact-session-host-engine")
        report[phase]["matches_stock"]=all(
            pkg in report[side] and report[side][pkg]["passed"]>0 and
            report[side][pkg]["exit"]==(101 if report[side][pkg]["failed"] else 0)
            for pkg in packages for side in ("stock","rung3")
        ) and all(report["stock"][pkg][key]==report[phase][pkg][key]
                  for pkg in packages for key in ("passed","failed","ignored","cases_failed"))
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if not report["rung3"]["matches_stock"]:
        raise SystemExit("Integrated results differ from stock. See evidence.json.")
    if not ok or not stock_ok:
        print("Stock and linked failures match. Rung 3 remains blocked.",flush=True)
        return


try:
    main()
finally:
    shutil.rmtree(dest)

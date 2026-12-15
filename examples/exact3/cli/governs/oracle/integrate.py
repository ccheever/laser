"""Reconstruct the exported index and compare both unfiltered test suites."""
import os, json, hashlib, collections
from pathlib import Path
import re
import shutil
import subprocess
import sys


def results(raw):
    counts = re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;", raw, re.M)
    return dict(zip(["passed", "failed", "ignored"],
                    [sum(map(int, col)) for col in zip(*counts)]))


def failures(raw):
    blocks = re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=\n---- |\nfailures:\n)", raw, re.M | re.S)
    # PIDs vary. Keep every failure, including stdout before the assertion.
    return {name: re.sub(r"\(\d+\) panicked at", "panicked at", body).replace(
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n", ""
    ).strip() for name, body in blocks}



def repository(repo, s, env, build, evidence):
    cmd=["cargo","build","--offline","--locked","-p","exact-governs","--lib","--message-format=json"]
    data=subprocess.check_output(cmd,cwd=repo,env=env,text=True)
    evidence["commands"].append(dict(cmd=" ".join(cmd),build=build,exit=0))
    libs=[row["filenames"][0] for row in map(json.loads,data.splitlines())
          if row["reason"]=="compiler-artifact" and row["filenames"][0].endswith((".rlib",".so"))]
    crate=next(path for path in libs if Path(path).name.startswith("libexact_governs"))
    program=s/"repository"
    flags=["-L",s/"target/debug/deps","-L",s]
    for path in sorted({Path(x).parent for x in libs}): flags.extend(["-L",path])
    cmd=["rustc","--edition=2021",Path("oracle/repository.rs").resolve(),*flags,
         "--extern","exact_governs="+crate,"-o",program]
    subprocess.run(cmd,cwd=repo,env=env,check=True)
    evidence["commands"].append(dict(cmd="rustc --edition=2021 oracle/repository.rs -L <cargo artifact dirs> --extern exact_governs=<rlib> -o $LANE_ROOT/scratch/repository",build=build,exit=0))
    path=s/f"{build}-repository.txt"
    with path.open("wb") as stream:
        subprocess.run([program],cwd=repo,env=env,stdout=stream,check=True)
    evidence["commands"].append(dict(cmd="$LANE_ROOT/scratch/repository",build=build,exit=0))
    with path.open() as stream:
        counts=collections.Counter(line.split(" ",1)[0] for line in stream)
    return dict(rows=dict(counts),sha256=hashlib.file_digest(path.open("rb"),"sha256").hexdigest())

def integrated(s, rust, evidence):
    repo = s/"repo"
    if not repo.exists():
        shutil.copytree(rust, repo, symlinks=True)
    subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
    # Rebuild the index from the export, including tracked ignore exceptions.
    names = [p.relative_to(rust) for p in rust.rglob("*") if not p.is_dir() or p.is_symlink()]
    manifest = Path("cli/governs/Cargo.toml")
    shutil.copy2(rust/manifest, repo/manifest)
    subprocess.run(["git", "add", "-f", "--pathspec-from-file=-", "--pathspec-file-nul"],
                   input=b"\0".join(os.fsencode(n) for n in names), cwd=repo, check=True,
                   env={**os.environ,"GIT_LITERAL_PATHSPECS":"1"})
    tracked = subprocess.check_output(["git","ls-files","-z"],cwd=repo).split(b"\0")[:-1]
    assert set(tracked) == {os.fsencode(p) for p in names}
    evidence["indexed_files"] = len(names)
    output = Path("oracle/failures")
    output.mkdir(exist_ok=True)
    env = dict(os.environ,CARGO_PROFILE_DEV_DEBUG="0",RUST_TEST_THREADS="1")
    env.pop("EXACT_BLESS",None)
    env.pop("RUST_BACKTRACE",None)
    info = {}
    seen = {}
    for build in ("stock","adapter"):
        if build=="adapter":
            subprocess.run([sys.executable,"oracle/adapter/build.py"],check=True)
            evidence["commands"].append(dict(cmd="python3 oracle/adapter/build.py",exit=0))
        info[build]={}
        seen[build]={}
        for package in ("exact-governs","exact-cli"):
            cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",package]
            log=s/f"{build}-{package}.log"
            with log.open("w") as stream:
                status=subprocess.run(cmd,cwd=repo,env=env,stdout=stream,stderr=subprocess.STDOUT).returncode
            raw=log.read_text()
            report=results(raw)
            errors=failures(raw)
            report.update(exit=status,failures=sorted(errors))
            if not report.get("passed") or len(errors)!=report.get("failed") or status and not errors:
                report["incomplete"]=True
                errors["runner"]=raw[-3000:]
            seen[build][package]=errors
            evidence["commands"].append(dict(cmd=" ".join(cmd),build=build,exit=status))
            info[build][package]=report
            print(build,package,report,flush=True)
            text="\n\n".join(f"---- {name} stdout ----\n{errors[name]}" for name in sorted(errors))
            (output/f"{build}-{package}.txt").write_text(text.replace(str(s),"$LANE_ROOT/scratch")+"\n")
        info[build]["repository"]=repository(repo,s,env,build,evidence)
        print(build,info[build]["repository"],flush=True)
    info["same_repository_output"]=info["stock"]["repository"]==info["adapter"]["repository"]
    info["same_failure_output"]=seen["stock"]==seen["adapter"]
    info["passed"]=all(info["adapter"][name]["exit"]==0 for name in ("exact-governs","exact-cli"))
    evidence["rung3"]=info
    return info["passed"]

"""Fresh pin survey in addition to the exhaustive split-archive audit.

Select one fault per production source, compile every transitive consumer
of the changed file, and link those definitions before a shared fallback
for the rest. Every trial runs the entire native comparison object.
"""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile

base = Path(__file__).resolve().parents[1]
work = Path(os.environ["AT_WORK"]).resolve() / "selection"
folder = work / "survey"
mac = platform.system() == "Darwin"
lib = folder / ("base.dylib" if mac else "base.so")


def run_trial(name):
    path = folder / name
    part = Path(name).read_text().replace('from "types.lsrk" import AtRequiredLinks\n', '')
    source = (path/"before").read_text() + part + (path/"after").read_text()
    Path("trial.lsrk").write_text(source)
    Path("types.lsrk").write_bytes((work/"types.lsrk").read_bytes())
    env = dict(os.environ, LASER_CACHE_DIR=str(Path.cwd()/"cache"))
    Path("cache").mkdir()
    build = subprocess.run([env["LASER"], "build", "trial.lsrk", "--release", "--lean",
                            "--static-lib", "trial.a", "--emit-abi", "abi"],
                           env=env, text=True, capture_output=True)
    token = sha256(part.encode()).hexdigest()
    log = path / token
    if build.returncode:
        diagnostic = build.stdout + build.stderr
        if not ("LSR" in diagnostic or "trial.lsrk: K line " in diagnostic):
            raise RuntimeError(diagnostic)
        log.write_text("build refusal\n" + diagnostic)
        return 1
    args = (["-Wl,-force_load,trial.a"] if mac else
            ["-Wl,--whole-archive", "trial.a", "-Wl,--no-whole-archive"])
    subprocess.run(["cc", work/"expected.o", *args, lib, "-lm", "-o", "trial"], check=True)
    # Make the dynamic fallback incapable of silently taking over an
    # affected entry. Require a definition in the executable itself.
    symbols = subprocess.check_output(["nm", "-g", "-U" if mac else "--defined-only", "trial"],
                                      text=True)
    defined = set(re.findall(r" T _?laser_(\w+)", symbols))
    if defined != set((path/"exports").read_text().splitlines()):
        raise RuntimeError("different linked exports")
    trial = subprocess.run(["./trial"], timeout=60)
    log.write_text(f"exit {trial.returncode}\n")
    return trial.returncode


def glyph_seed():
    # The sampled range operator is refused by the parser. Require
    # another, well-formed change to be rejected by the actual vectors.
    name = "glyph.lsrk"
    original = Path(name).read_text()
    changed = original.replace("if display[p]==7:", "if display[p]==8:", 1)
    if changed == original:
        raise RuntimeError("glyph root selector missing")
    cwd = Path.cwd()
    try:
        with tempfile.TemporaryDirectory(dir=folder) as tmp:
            os.chdir(tmp)
            Path(name).write_text(changed)
            status = run_trial(name)
    finally:
        os.chdir(cwd)
    log = folder/name/sha256(changed.encode()).hexdigest()
    if status != 1 or log.read_text() != "exit 1\n":
        raise RuntimeError("expected a value rejection in glyph.lsrk")
    return dict(was="display[p]==7", became="display[p]==8", outcome="exit 1")


def run():
    import partition
    import replay
    folder.mkdir(exist_ok=True)
    args = (["-dynamiclib", "-Wl,-all_load", "libselection.a"] if mac else
            ["-shared", "-Wl,--whole-archive", "libselection.a", "-Wl,--no-whole-archive"])
    subprocess.run(["cc", *args, "-o", lib], cwd=work, check=True)
    program = replay.source()
    if program != (work/"selection.lsrk").read_text():
        raise RuntimeError("selection changed during build")
    results = {}
    for name in Path("order").read_text().splitlines():
        if name.startswith("../"):
            continue
        path = folder / name
        path.mkdir(exist_ok=True)
        _, hot = partition.split(program, Path(name))
        original = partition.implementation(Path(name))
        before, after = hot.split(original)
        (path/"before").write_text(before)
        (path/"after").write_text(after)
        exports = re.findall(r"@export_abi\npub fn (\w+)",hot)
        if not exports:
            raise ValueError(name)
        (path/"exports").write_text("\n".join(exports))
        for old in path.glob("?"*64):
            old.unlink()
        out = path/"result.tsv"
        with tempfile.TemporaryDirectory(dir=folder) as tmp:
            (Path(tmp)/name).write_bytes(Path(name).read_bytes())
            env = dict(os.environ, SELECTION_SURVEY=str(Path(__file__).resolve()))
            command = ['kmutate', name, '--root', '.', '--jobs', '1', '--max', '1', '--seed', '1',
                       '--out', str(out), '--run',
                       'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$SELECTION_SURVEY" ' + name]
            result = subprocess.run(command, env=env, cwd=tmp, capture_output=True, text=True)
            (path/"command.log").write_text(result.stdout + result.stderr)
        logs = {f.name:f.read_text().splitlines()[0] for f in path.glob("?"*64)}
        if result.returncode not in (0,1) or len(logs)!=2 or logs.pop(sha256(original.encode()).hexdigest())!="exit 0":
            raise RuntimeError(name + " invalid trial: " + (path/"command.log").read_text()[-1200:])
        row, = csv.DictReader(out.read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE)
        status, = logs.values()
        if (status == "exit 0") != (row["result"] == "SURVIVED"):
            raise ValueError(row)
        results[name] = dict(row, outcome=status, exports=len(exports))
        if status == "build refusal":
            token, = logs
            results[name]["diagnostic"] = (path/token).read_text().splitlines()[1][:300]
        print(name, row["result"], status, flush=True)
        (folder/"results.json").write_text(json.dumps(results,indent=2)+"\n")
    results["glyph.lsrk"]["additional"] = glyph_seed()
    (folder/"results.json").write_text(json.dumps(results,indent=2)+"\n")
    return results


if __name__ == "__main__":
    if sys.argv[1:]:
        sys.exit(run_trial(sys.argv[1]))
    run()

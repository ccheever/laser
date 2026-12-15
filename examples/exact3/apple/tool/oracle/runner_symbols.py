"""Inspect the exact two linker inputs chosen by clock_selection.rs."""
from pathlib import Path
import hashlib
import json
import os
import subprocess


def symbols(root, app, archive, reader, prefix):
    r = subprocess.run([*reader, "-jCU", str(archive)], capture_output=True, text=True)
    rows = r.stdout.splitlines()
    boot = [s for s in rows if "boot_inner" in s]
    runners = [s for s in boot if s.startswith("<exact_runner::runner::Runner<")
               and ">>::boot_inner::<" in s]
    record = dict(exit=r.returncode, symbols=len(rows), boot_symbols=len(boot),
                  matches=runners, runner_count=len(runners),
                  qualifying=[s for s in runners if "CapturedInputs<false, true>" in s])
    if r.returncode:
        record["diagnostic"] = r.stderr.splitlines()[0].replace(str(root), "$AT_WORK")
    (root/"joined"/f"{app}.{prefix}symbols").write_text(r.stdout)
    (root/"joined"/f"{app}.{prefix}nm.log").write_text(r.stderr)
    return record


def rust_reader():
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    info = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(line[6:] for line in info.splitlines() if line.startswith("host: "))
    return Path(sysroot)/"lib/rustlib"/host/"bin/llvm-nm"


def inspect(root):
    records = {}
    for app in ("clockless-vector", "clockless-image-list"):
        directory = root/"clock-products"/f"simulator-{app}-release"
        for line in (directory/"link.map").read_text(errors="replace").splitlines():
            _, sep, obj = line.partition("] ")
            if not sep:
                continue
            archive, sep, member = obj.partition(".a(")
            if sep and "/libexact_apple_" in archive and member.startswith("exact_apple_"):
                path = Path(archive+".a")
                if not path.resolve().is_relative_to(root.resolve()):
                    raise ValueError("expected a private catalogue")
                break
        else:
            raise RuntimeError("missing Apple archive")
        entry = dict(archive=path.name, sha256=hashlib.sha256(path.read_bytes()).hexdigest())
        entry["xcode"] = symbols(root, app, path, ["xcrun", "llvm-nm"], "")
        reader = rust_reader()
        if reader.is_file():
            entry["rust"] = symbols(root, app, path, [str(reader)], "rust-")
        records[app] = entry
    return records


if __name__ == "__main__":
    work = Path(os.environ["AT_WORK"])
    result = inspect(work)
    text = json.dumps(result, indent=2)+"\n"
    (work/"joined/runner-symbols.json").write_text(text)
    print(text, end="")

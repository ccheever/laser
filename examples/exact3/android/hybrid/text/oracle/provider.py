"""Install the text owner in the Tier-2 adapter's disposable workspace."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

group = Path(__file__).resolve().parents[1]
src = group / "vendor/android"
os.chdir(src)
sys.path.insert(0, str(src / "oracle"))
import integrate
import source


def build(out):
    out.mkdir(parents=True, exist_ok=True)
    snapshots = sorted((group.parents[2] / "base/snapshot").glob("[0-9][0-9][0-9]"))
    for file in sorted(Path("vendor/base").glob("*.lsrk")):
        same = [p.name for p in snapshots if (p/file.name).is_file()
                and (p/file.name).read_bytes() == file.read_bytes()]
        print("text provider", file, "matches", same, flush=True)
        assert snapshots[-1].name in same
    commands = []
    results = {}
    def run(*args):
        commands.append(" ".join(["$LASER", *map(str, args)]))
        return subprocess.check_output([os.environ["LASER"], *args], cwd=out, text=True)
    programs = [
        ("android", source.portable(), None),
        ("owned", source.owner(), "TaSession"),
        ("jni_owner", source.private(source.portable()) + source.join("jni/bridge"), "TaJni"),
    ]
    for name, body, owner in programs:
        path = name + ".lsrk"
        (out / path).write_text(body)
        flags = ["--owner", owner] if owner else []
        report = json.loads(run("verify", path, "--lean", "--json"))
        assert report["ok"] and report["lean_certify_ok"]
        count = report["lean_approved_sites"]
        results[name] = dict(approved=count, residual=report["lean_total_sites"] - count)
        run("build", path, *flags, "--release", "--lean", "--emit-abi", ".",
            "--static-lib", "lib" + name + ".a")
        print(name, results[name], flush=True)
    run("build", "android.lsrk", "--target=wasm32", "--release", "--lean", "-o", "android.wasm")
    (out / "provider.json").write_text(json.dumps(dict(commands=commands, lean=results), indent=2))


def install(tree):
    # The stock tree links top-level directories. Split only this tree's
    # text link before copying the selected provider into the overlay.
    original = Path(os.environ["RUST_TREE"]).resolve()
    target = tree / "text"
    assert target.is_symlink() and target.resolve() == original / "text"
    target.unlink()
    target.mkdir()
    for path in (original / "text").iterdir():
        if path.name != "android":
            (target / path.name).symlink_to(path)
    package = target / "android"
    shutil.copytree(original / "text/android", package)
    integrate.adapter(original, package / "src")
    assert not (package / "build.rs").exists()
    shutil.copyfile("oracle/adapter/build.rs", package / "build.rs")


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve())
    if len(sys.argv) > 2:
        install(Path(sys.argv[2]).resolve())

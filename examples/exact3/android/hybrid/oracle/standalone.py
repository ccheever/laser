"""Stage the pinned parent dependencies consumed by standalone tests.

These groups fingerprint whole driver files, including unrelated parent
commands. Their existing check.sh and receipts run unmodified. Keep the
live package tests, ABI and all actual group releases on the current tree.
"""
import ast
import csv
import importlib.util
import os
import subprocess
import sys
import tempfile
from pathlib import Path
import shutil

ARCHIVE = Path(__file__).with_suffix("")
PINNED = {"lead", "effects", "text", "colours", "media", "delta", "flight"}


def helpers(source, excluded):
    # Compare every imported definition, constant and import except for
    # parent-only entry points. Fail on any new or changed common helper.
    tree = ast.parse(source.read_bytes())
    return [ast.dump(node) for node in tree.body
            if not isinstance(node, ast.FunctionDef) or node.name not in excluded]


def pin(folder, name, excluded):
    path = folder / "oracle" / name
    frozen = ARCHIVE / (name + ".snapshot")
    if helpers(path, excluded) != helpers(frozen, excluded):
        raise RuntimeError(f"standalone driver drift in {name}")
    shutil.copyfile(frozen, path)


def ownership(path):
    with path.open() as fp:
        return [row[:3] for row in csv.reader(fp, delimiter="\t")]


PAIRED = {"effects": ["effects", "flight", "session"],
          "media": ["media", "delta", "session"],
          "flight": ["media", "dialogs", "delta", "flight"]}


def releases(folder, group):
    # Load each composer from the staged tree, including the version
    # actually checked by the group's archived input hashes.
    spec = importlib.util.spec_from_file_location("composer", folder / "oracle/combined.py")
    composer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(composer)
    composer.ROOT = folder
    for groups in ([[group], PAIRED[group]] if group in PAIRED else [[group]]):
        with tempfile.TemporaryDirectory(dir=folder.parent) as tmp:
            out = Path(tmp)
            paths = composer.joined(out, groups)
            yield paths, {path.name: path.read_bytes() for path in out.iterdir()}


def stage(folder, group):
    if group not in PINNED:
        return
    before = list(releases(folder, group))
    pin(folder, "check.py", {"assignments", "main"})
    if group != "lead":
        pin(folder, "combined.py", {"group_copy", "execute_groups", "main"})
    if group == "flight":
        pin(folder, "integration.py", {"integration"})
        manifest = folder / "GROUPS.tsv"
        frozen = ARCHIVE / "GROUPS.tsv.snapshot"
        if ownership(manifest) != ownership(frozen):
            raise RuntimeError("standalone group assignment changed")
        shutil.copyfile(frozen, manifest)
    if group == "effects":
        # The sweep includes the complete shared directory. The five
        # optional queues were published later. Their independent tests
        # and the joined compatibility test run in the current parent.
        additions = (ARCHIVE / "effects-shared.txt").read_text().splitlines()
        for owner in ("effects", "flight", "session"):
            manifest = folder / owner / "join.txt"
            paths = {(manifest.parent / line.split("#")[0].strip()).resolve()
                     for line in manifest.read_text().splitlines()}
            if paths.intersection(folder / name for name in additions):
                raise RuntimeError(f"{owner} now imports a queue extension")
        # These providers are composed by the parent only. No group
        # can import them through the pre-publication effects graph.
        published = folder / "shared/published"
        for owner in ("effects", "flight", "session"):
            paths = (folder / owner / "join.txt").read_text().splitlines()
            if any((folder / owner / name).resolve().is_relative_to(published)
                   for name in paths):
                raise RuntimeError(f"{owner} now uses published providers")
        shutil.rmtree(published)
        for name in additions:
            path = folder / name
            assert path.resolve().is_relative_to(folder / "shared")
            path.unlink()
        for name in ("shared/README.md", "shared/check.sh",
                     "shared/mutation-survivors.tsv", "shared/oracle/check.py"):
            shutil.copyfile(ARCHIVE / (name.replace("/", "-") + ".snapshot"), folder / name)
    if before != list(releases(folder, group)):
        raise RuntimeError(f"{group} release changed under standalone driver")


def environment(group):
    env = os.environ.copy()
    if group == "lead":
        # The field driver restores old source mtimes for Cargo reuse.
        # Its build.rs must never inherit the joined provider link flags.
        target = Path(env["CARGO_TARGET_DIR"]).resolve() / "standalone-fields"
        env["CARGO_TARGET_DIR"] = str(target)
    return env


def main():
    import combined
    if len(sys.argv) != 2 or sys.argv[1] not in combined.groups():
        raise SystemExit("use python3 oracle/standalone.py GROUP from android/hybrid")
    group = sys.argv[1]
    out = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "android_hybrid/standalone"
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        combined.WORK = Path(tmp)
        cwd = combined.group_copy(group)
        evidence = cwd / "evidence.json"
        evidence.unlink(missing_ok=True)
        subprocess.run(["bash", "./check.sh"], cwd=cwd,
                       env=dict(environment(group), TMPDIR=tmp), check=True)
        shutil.copyfile(evidence, out / f"{group}.json")
    print(out / f"{group}.json")


if __name__ == "__main__":
    os.environ.setdefault("TMPDIR", tempfile.gettempdir())
    sys.dont_write_bytecode = True
    main()

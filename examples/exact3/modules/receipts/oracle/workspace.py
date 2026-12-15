"""Isolate the registry and its transitive libraries without resolving unrelated git repos."""
import re, shutil
from pathlib import Path


def prepare(rust, work, run):
    todo = [Path("modules/registry")]
    seen = set()
    while todo:
        path = todo.pop()
        if path in seen:
            continue
        seen.add(path)
        src, dst = rust / path, work / path
        dst.mkdir(exist_ok=True, parents=True)
        manifest = (src / "Cargo.toml").read_text()
        if path.as_posix() not in ("modules/registry", "modules/packages/notifications"):
            manifest = re.sub(r'(?ms)^\[[^\n]*dev-dependencies\].*?(?=^\[|\Z)', '', manifest)
        for dep in re.findall(r'(?m)^[^#\n]*?\{[^}\n]*?path\s*=\s*"([^"]+)"', manifest):
            todo.append((src / dep).resolve().relative_to(rust))
        (dst / "Cargo.toml").write_text(manifest)
        for child in src.iterdir():
            if child.name == "Cargo.toml" or (child / "Cargo.toml").exists():
                continue
            target = dst / child.name
            if child.name == "declarations":
                if target.is_symlink(): target.unlink()
                shutil.copytree(child, target, dirs_exist_ok=True)
            elif child.name == "src" and path.name in ("receipts","oauth","notifications","doubles"):
                shutil.copytree(child, target, dirs_exist_ok=True)
            elif not target.exists():
                target.symlink_to(child)
    if not (work / "kernel/tables").exists():
        (work / "kernel/tables").symlink_to(rust / "kernel/tables")
    if not (work / "kernel/style").exists():
        (work / "kernel/style").symlink_to(rust / "kernel/style")
    swift = work / "modules/apple-runtime"
    if not swift.exists():
        swift.symlink_to(rust / "modules/apple-runtime")
    root = (rust / "Cargo.toml").read_text()
    root = '[workspace]\nresolver="2"\nmembers=["modules/registry"]\n' + root[root.index('[workspace.package]'):]
    (work / "Cargo.toml").write_text(root)
    shutil.copyfile(rust / "Cargo.lock", work / "Cargo.lock")
    run("cargo", "tree", "--offline", cwd=work)
    def pins(p):
        return set(re.findall(r'name = "(.*?)"\nversion = "(.*?)"(?:\nsource = "(.*?)"\nchecksum = "(.*?)")?', (p / "Cargo.lock").read_text()))
    assert pins(work) <= pins(rust), pins(work) - pins(rust)

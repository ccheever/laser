"""Expose only the pinned, already cached browser package in scratch."""
import json
from pathlib import Path


def cached(tree):
    version=json.loads((tree/"package.json").read_text())["devDependencies"]["playwright-core"]
    folder=Path.home()/".bun/install/cache"/("playwright-core@"+version+"@@@1")
    manifest=folder/"package.json"
    if manifest.is_file():
        entry=json.loads(manifest.read_text())
        if entry.get("name")=="playwright-core" and entry.get("version")==version:
            return folder


def browser(tree):
    modules=tree/"node_modules"
    local=modules/"playwright-core"
    if local.is_dir():
        return "workspace"
    folder=cached(tree)
    if not folder or modules.is_symlink() or local.is_symlink():
        return "unavailable"
    modules.mkdir(exist_ok=True)
    local.symlink_to(folder,target_is_directory=True)
    return "cached "+json.loads((local/"package.json").read_text())["version"]

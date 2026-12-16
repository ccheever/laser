"""Use the exact Linux tools already in the local Bun cache when available."""
import json
import os
from pathlib import Path
import platform
import re


def configure(env,scratch):
    if env.get("EXACT_TS_TOOLS_DIR") or platform.system()!="Linux":
        return
    arch={"x86_64":"x64","aarch64":"arm64"}.get(platform.machine())
    if not arch:
        return
    source=Path(env["RUST_TREE"],"js/ts-build/src/lib.rs").read_text()
    versions=re.search(r'TOOLS_CACHE_SUBDIR: &str = "esbuild-([0-9.]+)-tsc-([0-9.]+)"',source)
    if not versions:
        return
    native=Path(env.get("XDG_CACHE_HOME") or Path.home()/".cache")/"exact/ts-tools"/(
        f"esbuild-{versions[1]}-tsc-{versions[2]}")
    if native.is_dir():
        return
    files={}
    cache=Path.home()/".bun/install/cache"
    for package,version,rel in [(f"@esbuild/linux-{arch}",versions[1],"bin/esbuild"),
                                (f"@typescript/typescript-linux-{arch}",versions[2],"lib/tsc")]:
        directory=cache/(package+"@"+version+"@@@1")
        manifest=directory/"package.json"
        if not manifest.is_file():
            return
        data=json.loads(manifest.read_text())
        if data.get("name")!=package or data.get("version")!=version:
            return
        program=directory/rel
        if not program.is_file() or not os.access(program,os.X_OK):
            return
        files[rel]=program
    root=scratch/"ts-tools"
    for rel,program in files.items():
        dest=root/rel
        dest.parent.mkdir(parents=True,exist_ok=True)
        dest.symlink_to(program)
    env["EXACT_TS_TOOLS_DIR"]=str(root.resolve())
    print("Using cached esbuild",versions[1],"and TypeScript",versions[2],flush=True)

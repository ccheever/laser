"""Make the pin's host-independent test dependencies available on Darwin."""
from pathlib import Path
import os
import platform
import shutil


def enable(crate, group):
    if platform.system() != "Darwin":
        return
    name = {"workers": "rustix", "access": "exact-gpu-web-fixture",
            "admission": "exact-gpu-manifest"}.get(group)
    if not name:
        return
    manifest = crate / "Cargo.toml"
    data = manifest.read_text()
    dep, = (line for line in data.splitlines()
            if line.startswith(name + " = ") and "optional" not in line)
    header = "[dev-dependencies]\n"
    if dep not in data.split(header)[1].split("\n[")[0]:
        manifest.write_text(data.replace(header, header + dep + "\n"))


def environment(stage, group):
    if group not in ("access", "admission", "workers") or platform.system() != "Darwin":
        return {}
    dest = stage / "fixtures" / group
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(Path(os.environ["RUST_TREE"]) / "gpu", dest / "gpu",
                    ignore=shutil.ignore_patterns("target", ".git"))
    # The access integration also stages the pinned game dependent.
    if group == "access":
        for item in Path(os.environ["RUST_TREE"]).iterdir():
            if item.is_dir() and item.name not in ("gpu", ".git", "target"):
                (dest / item.name).symlink_to(item, target_is_directory=True)
    enable(dest / "gpu/vulkan", group)
    return {"RUST_TREE": str(dest)}

"""Refresh disposable source copies without rewriting identical files."""
from pathlib import Path
import os
import shutil


def refresh(source, target):
    if target.is_symlink() or (target.exists() and not target.is_dir()):
        target.unlink()
    target.mkdir(exist_ok=True)
    names={p.name for p in source.iterdir()}-{'target','.git'}
    for path in target.iterdir():
        if path.name in names:
            continue
        if path.is_symlink() or not path.is_dir():
            path.unlink()
        else:
            shutil.rmtree(path)
    for name in names:
        src=source/name
        dst=target/name
        if not src.is_symlink() and src.is_dir():
            refresh(src,dst)
            continue
        if dst.is_symlink():
            dst.unlink()
        elif dst.is_dir():
            shutil.rmtree(dst)
        if src.is_symlink():
            dst.unlink(missing_ok=True)
            dst.symlink_to(os.readlink(src))
        elif not (dst.is_file() and src.stat().st_mode==dst.stat().st_mode
                  and src.stat().st_size==dst.stat().st_size and src.read_bytes()==dst.read_bytes()):
            shutil.copy2(src,dst)

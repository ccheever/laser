"""Refuse to publish a group run spanning different pins or binaries."""
from pathlib import Path
import hashlib
import os
import shutil


def identity():
    def pin(file,key):
        if 'KPORT' in os.environ:
            return (Path(os.environ['KPORT'])/file).read_text().strip()
        return os.environ[key]

    def digest(key):
        path=shutil.which(os.environ[key])
        if path is None:
            raise SystemExit(f'{key} is unavailable')
        return hashlib.sha256(Path(path).read_bytes()).hexdigest()

    return dict(pins=dict(laser=pin('compiler-pin','K_PIN'),exact3=pin('exact3-pin','EXACT3_PIN')),
                compiler_sha256=digest('LASER'),checker_sha256=digest('LASER_LEAN_CHECK'))


def require_unchanged(initial, step):
    if identity()!=initial:
        raise SystemExit(f'compiler, checker or input pin changed during {step}, rerun on one pin')

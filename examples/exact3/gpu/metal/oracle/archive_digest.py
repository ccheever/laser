"""The base compression helper is file-private. Join the full provider first."""
from pathlib import Path


def stage(folder, dest):
    original=Path(folder,"vendor/base/007/digest.lsrk").read_bytes()
    extension=Path(folder,"archive/gm_stream.lsrk").read_bytes()
    Path(dest,"digest.lsrk").write_bytes(original+b"\n"+extension)

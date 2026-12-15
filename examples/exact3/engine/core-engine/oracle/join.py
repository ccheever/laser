"""Fixed order for local loans and dependency-private helpers."""
from pathlib import Path


def join(*files):
    return "\n".join(Path(f + ".lsrk").read_text() for f in files)


base = join('vendor/kernel/schema/types', 'vendor/base/002/text', 'vendor/kernel/schema/common')
sides = base + join('vendor/base/002/number', 'vendor/kernel/schema/numbers',
                    'vendor/kernel/schema/build/json', 'paint/sides')
inset = join("paint/linear", "paint/inset")
paint = base + inset + join("paint/border")

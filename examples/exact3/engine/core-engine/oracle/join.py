"""Fixed order for local loans and dependency-private helpers."""
from pathlib import Path


def join(*files):
    return "\n".join(Path(f + ".lsrk").read_text() for f in files)


base = join('vendor/kernel/schema/types', 'vendor/base/004/text', 'vendor/kernel/schema/common')
number = join('vendor/base/004/number').removeprefix(
    'from "fields.lsrk" import base_Decimal, base_Width\n')
sides = base + join('vendor/base/004/fields', 'vendor/base/004/radix') + number + join('vendor/kernel/schema/numbers',
                    'vendor/kernel/schema/build/json', 'paint/sides')
inset = join("paint/linear", "paint/inset")
paint = base + inset + join("paint/border")
packing = join("paint/packing").split("\n", 1)[1]
stack = (base + join("vendor/kernel/schema/node", "vendor/kernel/schema/paint_order",
                     "types") + packing + join("paint/stacking", "paint/stacking_absent"))
engine = stack + inset + join("paint/border")

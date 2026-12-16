"""Fixed order for local loans and dependency-private helpers."""
from ce_providers import join, bytecode, panel_tabs


tabs = panel_tabs()
base = join('vendor/kernel/schema/types', 'vendor/base/006/text', 'vendor/kernel/schema/common')
number = join('vendor/base/006/number').removeprefix(
    'from "fields.lsrk" import base_Decimal, base_Width\n')
pull = '\n'.join(line for line in join('vendor/base/006/pull').splitlines() if not line.startswith('from ')) + '\n'
sides = base + join('vendor/base/006/fields', 'vendor/base/006/radix') + number + pull + join('vendor/kernel/schema/numbers',
                    'vendor/kernel/schema/build/json', 'paint/catalogue', 'paint/decimal', 'paint/build_errors', 'paint/sides')
# The build-script adapter uses the same owners as the full graph.
# Only in-call functions can borrow the output arena.
sides += '\n'.join(
    line.removeprefix('pub ') if 'Arena[' in line else line
    for line in join('shared/build_store').splitlines() if not line.startswith('from ')
) + '\n'
inset = join("paint/linear", "paint/inset")
colours = (join('vendor/base/006/fields') + number + inset +
           join('paint/decimal', 'paint/border', 'paint/diagnostics', 'paint/ancestry'))
paint = base + bytecode() + colours
packing = join("paint/packing").split("\n", 1)[1]
schema_rows = join("native/vendor/schema/rom", "native/vendor/schema/rows")
stack = (base + bytecode() + schema_rows + join("vendor/kernel/schema/node", "vendor/kernel/schema/paint_order",
                     "types") + packing + join("paint/index", "paint/stacking", "paint/stacking_absent"))
engine = stack + colours

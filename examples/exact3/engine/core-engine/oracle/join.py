"""Fixed order for local loans and dependency-private helpers."""
from ce_providers import join, bytecode, panel_tabs


tabs = panel_tabs()
base = join('vendor/kernel/schema/types', 'vendor/base/004/text', 'vendor/kernel/schema/common')
number = join('vendor/base/004/number').removeprefix(
    'from "fields.lsrk" import base_Decimal, base_Width\n')
pull = '\n'.join(line for line in join('vendor/base/004/pull').splitlines() if not line.startswith('from ')) + '\n'
sides = base + join('vendor/base/004/fields', 'vendor/base/004/radix') + number + pull + join('vendor/kernel/schema/numbers',
                    'vendor/kernel/schema/build/json', 'paint/catalogue', 'paint/build_errors', 'paint/sides')
inset = join("paint/linear", "paint/inset")
paint = base + bytecode() + inset + join("paint/border", "paint/diagnostics")
packing = join("paint/packing").split("\n", 1)[1]
schema_rows = join("native/vendor/schema/rom", "native/vendor/schema/rows")
stack = (base + bytecode() + schema_rows + join("vendor/kernel/schema/node", "vendor/kernel/schema/paint_order",
                     "types") + packing + join("paint/index", "paint/stacking", "paint/stacking_absent"))
engine = stack + inset + join("paint/border", "paint/diagnostics")

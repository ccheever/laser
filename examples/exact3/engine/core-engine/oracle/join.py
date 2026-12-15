"""Fixed order for local loans and dependency-private helpers."""
from pathlib import Path
import re


def join(*files):
    return "\n".join(Path(f + ".lsrk").read_text() for f in files)


def bytecode(shared=''):
    # Match the provider selection in core-plan/bytecode/oracle/join.py.
    # State already supplies CE_BAD and CE_SPACE in the full graph.
    def select(file, names):
        source = join('vendor/engine/core-eval/' + file)
        blocks = re.split(r'(?=^(?:pub )?(?:fn|const|record) )', source, flags=re.M)
        for name in names:
            block, = [b for b in blocks if re.match(r'(?:pub )?(?:fn|const) '+name+r'\b', b)]
            if re.search(r'^const '+name+r':', shared, re.M):
                assert block.strip() in shared.splitlines()
            else:
                yield block
    return '\n'.join([join('vendor/engine/core-plan/types'),
                      *select('strings', ['CE_BAD', 'CE_SPACE']),
                      *select('wire', ['CE_WIDTH', 'ce_instruction']),
                      join('vendor/engine/core-plan/bytecode/scan')])


# The other panel queries require the full binding and node tables.
panels = join('vendor/engine/core-plan/sites/panels')
tabs = panels[panels.index('pub fn cp_tabs('):panels.index('fn cp_sites_deferred(')]


base = join('vendor/kernel/schema/types', 'vendor/base/004/text', 'vendor/kernel/schema/common')
number = join('vendor/base/004/number').removeprefix(
    'from "fields.lsrk" import base_Decimal, base_Width\n')
sides = base + join('vendor/base/004/fields', 'vendor/base/004/radix') + number + join('vendor/kernel/schema/numbers',
                    'vendor/kernel/schema/build/json', 'paint/sides')
inset = join("paint/linear", "paint/inset")
paint = base + bytecode() + inset + join("paint/border")
packing = join("paint/packing").split("\n", 1)[1]
schema_rows = join("native/vendor/schema/rom", "native/vendor/schema/rows")
stack = (base + bytecode() + schema_rows + join("vendor/kernel/schema/node", "vendor/kernel/schema/paint_order",
                     "types") + packing + join("paint/index", "paint/stacking", "paint/stacking_absent"))
engine = stack + inset + join("paint/border")

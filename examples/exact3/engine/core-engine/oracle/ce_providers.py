"""Load shared providers only when a caller has selected the engine root."""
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


def panel_tabs():
    # The other panel queries require the full binding and node tables.
    panels = join('vendor/engine/core-plan/sites/panels')
    return panels[panels.index('pub fn cp_tabs('):panels.index('fn cp_sites_deferred(')]

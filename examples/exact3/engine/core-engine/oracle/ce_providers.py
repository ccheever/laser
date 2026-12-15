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


def canonical(shared=''):
    # Use the declaration prefix of core-route's order. The windows/fields
    # subset may already contain the location crate's URI byte predicates.
    root = Path('vendor/engine/core-route')
    order = (root / 'order').read_text().split()
    names = set(re.findall(r"^(?:pub )?fn (loc_\w+)\(", shared, re.M))
    parts = []
    for stem in order[:order.index('declarations')+1]:
        body = (root / (stem + '.lsrk')).read_text()
        if stem.startswith('vendor/'):
            body = re.sub('^(from .*|@export_abi)$', '', body, flags=re.M)
        body = re.sub(r'^(  )+', lambda m: '\t' * (len(m[0]) // 2), body, flags=re.M)
        for block in re.split(r'(?=^(?:pub )?fn loc_)', body, flags=re.M):
            name = re.match(r'(?:pub )?fn (loc_\w+)\(', block)
            if name and name[1] in names:
                assert block.strip() in shared, name[1]
            else:
                parts.append(block)
    return '\n'.join(parts)


def kept_declaration():
    # The predicate is independent of the value decoder and hash providers.
    kept = join('vendor/engine/core-data/kept')
    start = kept.index('@export_abi\npub fn cd_kept_declared(')
    return kept[start:kept.index('\n\n', start)] + '\n'


# The product constructor borrows the same raw sample as viewport.
viewport = ('viewport/vendor/core/types', 'viewport/vendor/core/fonts/range',
            'viewport/vendor/core/geometry/env', 'viewport/sample')


def column_index():
    # Weight-table selection does not read the metric row store.
    metrics = join('vendor/kernel/schema/metrics')
    start = metrics.index('fn sc_column_index(')
    return metrics[start:metrics.index('\n\n', start)] + '\n'

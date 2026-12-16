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
        if stem == 'vendor/base/007/text':
            # core-route's 007 text is identical to our 006 copy.
            # The full graph and URL archive already stage it.
            if not re.search(r'^(?:pub )?fn base_validate\(', shared, re.M):
                parts.append(join('vendor/base/006/text'))
            continue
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


def saved_image(shared=''):
    # cd_decode_for_account borrows the plan's binary value reader
    # and conformance check. Keep one copy of each state helper.
    units = []
    def add(text, anchor):
        if anchor in shared:
            assert text.strip() in shared, anchor
        else:
            units.append(text)
    strings = join('vendor/engine/core-eval/strings')
    for start in ('const CE_BAD:', 'fn ce_width(', 'fn ce_scalar(', 'fn ce_valid('):
        at = strings.index(start)
        add(strings[at:strings.index('\n\n', at)], start)
    for name in ('CE_LONG', 'CE_SPACE', 'CE_UNCHANGED'):
        line = next(r for r in strings.splitlines() if r.startswith('const ' + name + ':'))
        add(line, 'const ' + name + ':')
    for start in ('fn ce_writer(', 'fn ce_byte(', 'fn ce_copy(', 'fn ce_put('):
        at = strings.index(start)
        add(strings[at:strings.index('\n\n', at)], start)
    writer = join('vendor/engine/core-eval/types').split('\n\n', 1)[0]
    add(writer, 'record CeWriter:')
    value = join('vendor/engine/core-eval/value')
    at = value.index('fn ce_word(')
    add(value[at:value.index('\n\n', at)], 'fn ce_word(')
    for name in ('types', 'entry', 'reader'):
        text = join('vendor/plan/' + name)
        first = re.search(r'^(?:pub )?(?:fn|const|record) (\w+)', text, re.M)
        add(text, first[0])
    units.append(join(*('vendor/plan/values/' + s for s in
                        ('slots', 'scalar', 'page', 'fields', 'shared', 'text', 'value', 'shape'))))
    # Use the plan's postorder transport for the boot store. Leave out
    # its unrelated JSON, debug and schema query operations.
    writer = join('vendor/plan/writer')
    add(writer[:writer.index('fn plan_reader_string(')], 'fn plan_writer_len(')
    encode = join('vendor/plan/values/encode')
    units.append(encode[:encode.index('record PlanValuesPair:')])
    bridge = join('vendor/plan/values/bridge')
    units.append(bridge[:bridge.index('fn plan_values_schema(')])
    units.append(bridge[bridge.index('// One postorder event'):])
    data = 'vendor/engine/core-data/'
    lib = join(data + 'lib')
    units.append(next(line for line in lib.splitlines() if line.startswith('const CD_NONE:')))
    add(join(data + 'names'), 'fn cd_schema_names(')
    fields = join(data + 'fields')
    units.append(fields[fields.index('fn cd_eq('):fields.index('fn cd_record(')])
    kept = join(data + 'kept')
    units.append(kept[:kept.index('fn cd_ascii_word(')])
    units.append(kept[kept.index('@export_abi\npub fn cd_fetch_uses_secret('):
                      kept.index('// declaration contains')])
    units.append(kept[kept.index('fn cd_write16('):])
    image = join(data + 'image')
    units.append(image[:image.index('fn cd_emit_name(')])
    return '\n'.join(units) + '\n'


def retained(c):
    """Run the row-pair vectors and schema provider's own boundary cases."""
    import hashlib
    import runpy
    pair = runpy.run_path('engine/oracle/pairs.py')
    units = ['vendor/scene/types', 'vendor/scene/row_pairs', 'engine/pairs']
    code = join(*units) + '\n' + pair['tests']()
    data = 'vendor/engine/core-data/'
    sentinel, = [line for line in join(data + 'lib').splitlines() if line.startswith('const CD_NONE:')]
    code += '\n' + sentinel + '\n' + join(data + 'names', data + 'oracle/names')
    src = c.scratch / 'providers_test.lsrk'
    src.write_text(code)
    log = c.run(c.laser, 'test', src)
    matched, total = map(int, re.search(r'(\d+)/(\d+) passed', log).groups())
    assert matched == total and matched > 0
    wasm = src.with_suffix('.wasm')
    build = c.run(c.laser, 'build', src, '--release', '--lean', '--target=wasm32', '-o', wasm)
    counts = re.search(r'LEAN (\d+/\d+)', build)[1]
    assert int(c.run('node', 'oracle/wasm_test.js', wasm)) == total
    print(log.strip(), flush=True)
    return dict(tests=total, wasm_tests=total, wasm_lean=counts,
                sha256=hashlib.sha256(src.read_bytes()).hexdigest())

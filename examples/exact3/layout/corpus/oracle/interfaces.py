"""Render the public K signatures and the per-group adoption instructions."""
import csv
from collections import defaultdict
from pathlib import Path
import re
import sys


def rows(file):
    with Path(file).open(newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))


def record_table(source):
    records = re.findall(r'^pub record (\w+):\n((?:[ \t]+\w+: \w+\n)+)', source, re.M)
    if not records:
        return []
    result = ['| Record | Fields in declaration order |', '|---|---|']
    for name, fields in records:
        result.append(f'| `{name}` | ' + ', '.join(f'`{f.strip()}`' for f in fields.splitlines()) + ' |')
    return result + ['']


def render():
    clients = defaultdict(list)
    scope = {r['rust_path']: r['group'] for r in rows('scope.tsv')}
    catalog = {r['seam']: r for r in rows('shared/catalog.tsv')}
    exports = ['# Stable layout/corpus K exports', '',
               'Copy [shared.lsrk](shared.lsrk) and the indicated modules unchanged into one sibling directory. '
               'Import each record directly from its definition. The table and job imports use '
               '[table.lsrk](generator/vendor/base/table.lsrk) and [engine.lsrk](engine/engine.lsrk). '
               'An arena, its rows and all borrowed tapes live through one K invocation. '
               'The arena capacity is measured in bytes. Spans are zero-based and half-open. '
               'Discard a draft after a failed append unless the function documents rollback.', '',
               'The [sibling tests](shared/tests) exercise each module with its imports. '
               'A public K operation lending an arena is internal to the linked graph. '
               'Export a caller-slice entry point for the host. See [PLAN.md](PLAN.md) for tag and lifetime rules.', '',
               '## Frozen exchange records', '', *record_table(Path('shared.lsrk').read_text())]
    for seam in rows('SEAMS.tsv'):
        if seam['state'] == 'open':
            continue
        item = catalog.pop(seam['seam'])
        path = Path('shared') / (item['module'] + '.lsrk')
        source = path.read_text()
        names = re.findall(r'^pub (?:fn|record) (\w+)', source, re.M)
        exports.extend(['## ' + item['seam'], '', f'[{path}]({path})', '', item['use'], '',
                        *record_table(source)])
        public = False
        for line in source.splitlines():
            if line and not line[0].isspace():
                public = line.startswith('pub fn ')
            if line.startswith(('pub fn ', 'from ')):
                exports.append('* `' + line.rstrip(':') + '`')
            elif public and line.strip().startswith('requires '):
                exports[-1] += ' with `' + line.strip() + '`'
        exports.append('')
        by_group = defaultdict(list)
        for rust in filter(None, seam['rows waiting'].split(',')):
            by_group[scope[rust]].append(Path(rust).name)
        for group, paths in by_group.items():
            entry = (f'Import `{path}` for {item["seam"]}. {item["use"]} Use '
                     + ', '.join(f'`{name}`' for name in names) + ' in '
                     + ', '.join(f'`{name}`' for name in paths) + '.')
            clients[group].append('* ' + entry)
    if any(r['state'] == 'adopted' and r['seam'] == 'Distinct document and shape keys' for r in rows('SEAMS.tsv')):
        clients['generator'].append('The generator calls the key table in shared/keys.lsrk from generator/population.lsrk. '
                                    'lc_generate_population selects a range and publishes the three distinct counts together. '
                                    'The native and Wasm checks compare both sets for every corpus.')
    assert not catalog
    marker = '## Shared operations on Update 6'
    previous = Path('LEAD-NOTES.md').read_text().split(marker)[0].rstrip()
    notes = [previous, '', marker, '',
             'Use the [stable declarations and preconditions](EXPORTS.md) and copy the named modules as siblings. '
             'The [inventory](SEAMS.tsv) lists all files still waiting per interface. '
             'A file can have multiple dependencies. The line totals overlap. '
             'Published means an importing K test called the operations on both targets. '
             'Adopted means a production caller replaced the corresponding Rust work. '
             'Only [coverage tables](REPORT.md) record completed files. See [NEEDS.md](NEEDS.md) for external owners.', '',
             'Use the internal command tags in files.lsrk only with lc_file_complete. '
             'These are controller states. Dispatch the host I/O separately from the browser session. '
             'The reader in html.lsrk consumes classified events. Tokenization and entity decoding remain in the ledger adapter.', '',
             'The initial property handoff covered 40 rows and 15,338 lines. '
             'The native flex matrix compares the 52 gutter cases with original controls(), '
             'including both zero offers per direction. The adapter converts only the returned bytes and tree words.']
    for group, entries in sorted(clients.items()):
        notes.extend(['', '### ' + group, ''])
        if group == 'inline':
            notes += ['The live digest adapter lends both input pairs to lc_inline_digest_inputs in inline/selector.lsrk. '
                      'The K caller uses lc_control_digest_kind from shared/digests.lsrk. '
                      'The digest tests poison the unused pair and check refusal before publication.', '']
        if group == 'flex':
            notes += ['The scroll_flex producer uses shared/properties.lsrk to build and publish sorted rows. '
                      'See lc_flex_gutter in flex/scroll_flex.lsrk and flex/oracle/gutter.rs.', '']
        if group == 'blocks' and any(r['state'] == 'adopted' and r['seam'] == 'Vec<(String, Node)>' for r in rows('SEAMS.tsv')):
            notes += ['The viewport_direction producer uses lc_case_append from shared/cases.lsrk. '
                      'It returns one ordered batch of 24 names and trees to blocks/oracle/viewport.rs. '
                      'The native matrix also checks the family and rejects skipping the entire batch.', '']
        notes.extend(entries)
    return {'EXPORTS.md': '\n'.join(exports).rstrip() + '\n',
            'LEAD-NOTES.md': '\n'.join(notes).rstrip() + '\n'}


def update(check):
    for name, content in render().items():
        if check:
            assert Path(name).read_text() == content, f'Regenerate {name} with python3 -B oracle/interfaces.py'
        else:
            Path(name).write_text(content)


if __name__ == '__main__':
    update('--check' in sys.argv)

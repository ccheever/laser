"""Link the job operations requested by grid against its frozen types."""
import json
import os
import re
from pathlib import Path

from groups import local_helpers
from seams import digest, once

api = Path('vendor/layout/api')
groups = ('children', 'checkpoint', 'questions', 'fragments', 'flow', 'tree')


def source():
    files = {}

    def read(name):
        path = Path(os.path.normpath(api / (name + '.lsrk')))
        text = path.read_text()
        files[str(path)] = digest(text)
        return text

    def select(module, *symbols):
        text = read(module)
        blocks = []
        for name in symbols:
            block, = re.findall(r'^(?:(?:pub )?fn|const|record) ' + name + r'\b[^\n]*\n(?:\t[^\n]*\n)*',
                                text, re.M)
            blocks.append(block)
        return '\n'.join(blocks)

    # Follow the layout API's focused joins. Include each definition once.
    child = read('lists/child_list')
    parts = [
        read('shared'), read('../unit/types'), read('../unit/lib'), read('core/types'),
        read('lists/store'), read('lists/space'),
        child[:child.index('fn la_child_list_shift_y_from')],
        select('lists/child_list', 'la_child_append', 'la_child_list_push', 'la_released_links'),
        read('lists/lanes').split('fn la_lanes_container(')[0],
        read('graph/lifetime'),
        select('graph/payload', 'LA_GRAPH_WORDS', 'la_graph_offset', 'la_graph_id'),
        read('graph/drain').split('@export_abi')[0],
        select('graph/values', 'la_graph_node', 'la_graph_bit'),
        select('projection', 'LA_SESSION_FLOW', 'la_session_raw', 'la_session_store_flow'),
        select('core/pages', 'la_node_key_page_key_slot'),
        read('tree/children'), read('tree/scan'), read('tree/storage'),
        select('tree/tree', 'la_layout_tree_children', 'la_layout_tree_text_style',
               'la_layout_tree_text', 'LaTreeTextSource', 'la_layout_tree_text_source',
               'la_layout_tree_contains'),
        read('tree/job_tree').split('@export_abi')[0],
        select('tree/admission', 'la_tree_classify', 'la_tree_classify_stored'),
        select('tree/fields', 'la_tree_copy_text'),
    ]
    # The list owner's private empty placement and the API's public
    # empty frame answer have the same name. Match the upstream join.
    parts = [re.sub(r'\bla_child_empty\b', 'la_list_empty_placement', t) for t in parts]
    parts.extend(read('shared/grid_' + key) for key in groups)
    tests = [read('shared/grid_' + key + '_tests') for key in groups]
    # Only the test entries cross the Wasm boundary. Retain the stack
    # and its arena inside each call, as in the production owner join.
    parts.extend([read('core/budget'), local_helpers(read('shared/frames')),
                  local_helpers(read('shared/solvers').split('\n', 1)[1])])
    for path in map(Path, ('shared.lsrk','frame/step.lsrk','frame/control.lsrk','oracle/provider_turns.lsrk')):
        files[str(path)] = digest(path.read_text())
        parts.append(path.read_text())
    walk = Path('shared/walk.lsrk')
    files[str(walk)] = digest(walk.read_text())
    parts.append(walk.read_text())
    # Keep all upstream tests. Exercise the grid frame's stored selector as
    # a second way of starting the API's retained, two-page text walk.
    tree = tests[-1].split('pub fn test_la_grid_tree_short_loans')[0]
    tree = once(tree, 'test_la_grid_tree_borrow', 'test_la_grid_tree_selector')
    tests.append(once(tree,
        'la_box_children_new(edit walk: walk.as_mut_slice(), index: 0, generation: 7)',
        'gd_child_begin(plan: gd_child_walk(0), index: 0, generation: 7, edit walk: walk.as_mut_slice())'))
    return '\n'.join(parts + tests).replace('@export_abi\n', ''), files


# Perturb one operation in each published example and the grid selector.
# Each fault must fail its own test on all three arms.
faults = {
    'child_reuse': (r'let changed=la_grid_child_replace\(rows:, key: other,.*',
                    'let changed=LaChildEdit(status: 0, events: 34)'),
    'checkpoint_replaced': (r'row\[38\]=0x8000000000000003', 'row[38]=3'),
    'question_yield': (r'if not la_grid_cancel_question\(edit slot:, key:, edit returned: hold\): return false',
                       'if false: return false'),
    'fragment_retry': (r'if not la_grid_retire\(arena:, queue:,.*edit fifo: more.as_mut_slice\(\), value:,.*',
                       'if false: return false'),
    'flow_options': (r'value.has_static_rect=\(i&1\)!=0', 'value.has_static_rect=false'),
    'tree_borrow': (r'if i==0: m\[33\]=9', 'if i==0: m[33]=0x100000009'),
    'provider_turn': (r'let cold=gd_frame_allows_cold_inline_dispatch\(\)!=0', 'let cold=false'),
    'tree_selector': (r'gd_child_walk\(0\)', 'gd_child_walk(1)'),
}


def controls(text):
    for case, (pattern, change) in faults.items():
        start = text.index('pub fn test_la_grid_' + case + '(')
        end = text.find('\npub fn ', start)
        if end == -1:
            end = len(text)
        part, count = re.subn(pattern, change, text[start:end])
        assert count == 1, case
        text = text[:start] + part + text[end:]
    return text


def verify(run, laser, work, evidence, save=True):
    start = len(evidence["commands"])
    text, files = source()
    cases = re.findall(r'^pub fn (test_la_grid_\w+)\(', text, re.M)
    src = work / 'loans.lsrk'
    src.write_text(text)
    data = json.loads(run(laser, 'test', src, '--json'))
    assert data['passed'] == len(cases) == 16
    assert set(data['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
    assert sorted(t['name'] for t in data['entries'][0]['tests']) == sorted(cases)
    src.write_text(text.replace('pub fn test_la_grid_', '@export_abi\npub fn test_gd_job_'))
    module = work / 'loans.wasm'
    run(laser, 'build', src, '--target=wasm32', '--lean', '--release',
        '--wasm-ld-arg=-zstack-size=1048576', '-o', module)
    wasm = int(run('node', 'oracle/table.js', module))
    assert wasm == len(cases)
    bad = work / 'loans_changed.lsrk'
    bad.write_text(controls(text))
    rejected = json.loads(run(laser, 'test', bad, '--json', reject=True))
    names = sorted(f['test'] for f in rejected['failures'])
    assert names == sorted('test_la_grid_' + k for k in faults), rejected['failures']
    assert rejected['passed'] == len(cases) - len(faults)
    for failure in rejected['failures']:
        assert failure['pilot'] == 'Ok(0)' and failure['o3_success'] and failure['checked_success']
        assert all(failure[a] == failure['test'] + ' 0 0' for a in ('native-o3','native-asan-ubsan')), failure
    if save:
        report = {k: evidence[k] for k in ('rust', 'compiler', 'host', 'base')}
        report['compiler'] = os.environ.get('GRID_COMPILER_COMMIT') or report['compiler']
        report['commands'] = evidence['commands'][start:]
        report['loans'] = dict(sources=files, sha256=digest(text), tests=cases, arms=data['arms'],
                               wasm=wasm, refused=names, controls_sha256=digest(bad.read_text()))
        Path('oracle/job-loans.json').write_text(json.dumps(report, indent=2) + '\n')
    print('Layout job tests', len(cases), 'Wasm', wasm, 'rejected', len(names), flush=True)


def audit(data):
    report = json.loads(Path('oracle/job-loans.json').read_text())
    for pin in ('rust', 'compiler', 'base'):
        assert data[pin] == report[pin], pin
    text, files = source()
    loans = report['loans']
    assert loans['sources'] == files and loans['sha256'] == digest(text)
    assert loans['controls_sha256'] == digest(controls(text))
    assert loans['tests'] == re.findall(r'^pub fn (test_la_grid_\w+)\(', text, re.M)
    assert loans['wasm'] == len(loans['tests']) == 16
    assert set(loans['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
    assert loans['refused'] == sorted('test_la_grid_' + k for k in faults)
    print('Layout API loan tests per arm including Wasm', loans['wasm'], 'controls', len(faults))

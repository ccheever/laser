"""Call the stock engine from the pinned geometry test bodies."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


# These tests never instantiate an engine or issue a viewport call.
# Keep them in the stock and adapted Cargo rosters. Their source files
# need a separate dependency replay. clearance.py covers the owners case.
DEPENDENCIES = {
    'env_math_preserves_f64_cancellation_and_2_to_25_clamping': 'exact_core_layout::math::eval_ops',
    'keyboard_geometry_only_on_root_main': 'contract::compile',
    'grouped::grouped_class_padding_keeps_one_class_origin_and_refuses_computed_lists':
        'contract::compile_path_source_mapped',
    'inspector::keyed_info_requires_a_keyed_sheet_and_unique_valid_routes': 'contract::compile and Plan::decode',
    'inspector::keyed_modal_without_an_inspector_is_an_ordinary_sheet': 'contract::compile',
    'owners::route_clearance_does_not_silently_accept_unsupported_requests': 'contract::compile',
}


def cases(test_dir):
    result = {}
    paths = next(row['paths'].split(',') for row in csv.DictReader(open('../GROUPS.tsv'), delimiter='\t')
                 if row['group'] == 'geometry')
    for file in paths:
        path = Path(file)
        text = (test_dir / path.relative_to('engine/core-engine/tests')).read_text()
        prefix = '' if path.stem == 'layout_env_1245' else path.stem + '::'
        for flags, name in re.findall(r'(?m)^(?:#\[cfg\((\w+)\)\]\n)?#\[test\]\nfn (\w+)\(', text):
            assert prefix + name not in result
            result[prefix + name] = (file, flags)
        assert sum(row[0] == file for row in result.values()) == text.count('#[test]'), file
    return result


def copy(rust, tree):
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target', '.lake'))


def capture(tree, out, env, flags):
    tests = tree / 'engine/core-engine/tests'
    roster = cases(tests)
    expected = {name for name, (_, cfg) in roster.items() if not cfg or cfg in flags}
    wrapper = Path('../viewport/oracle/harvest.rs').read_text()
    wrapper = wrapper.replace('include!("transport.rs");', Path('../viewport/oracle/adapter/transport.rs').read_text())
    stock = Path(os.environ['RUST_TREE']) / 'engine/core-engine/src/viewport.rs'
    code = stock.read_text()
    start = code.index('pub(super) fn sample(')
    sample = code[start:code.index('\n}', start) + 2]
    wrapper += Path('oracle/answers.rs').read_text().replace('// STOCK_SAMPLE', sample)
    wrapper = wrapper.replace('{after}",', '{after}\\t{:?}\\t{:?}",')
    wrapper = wrapper.replace('v as u32).unwrap();',
                              'v as u32, dimensions(if op==4 {old} else {input}), dimensions(new)).unwrap();')
    body = (tests / 'layout_env_1245.rs').read_text()
    # Four siblings are owned and harvested by viewport. Leave them in
    # the unmodified integration target, exclude them from this capture.
    for name in ('preferences', 'root_lengths', 'text_size', 'container_units'):
        body, n = re.subn(r'#\[path = "[^"]+/' + name + r'.rs"\]\s*mod ' + name + r';', '', body)
        assert n == 1
    # Trait UFCS skips Deref. Send the one explicit call through the
    # same observer as the method calls. It forwards to the stock trait.
    assert body.count('EnvViewport::resize_with_sample(') == 1
    body = body.replace('EnvViewport::resize_with_sample(', 'CoreEngine::resize_with_sample(')
    entry = tests / 'ce_geometry.rs'
    entry.write_text(body.replace('use exact_core_engine::CoreEngine;', wrapper))
    out.unlink(missing_ok=True)
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine', '--features',
               'development', '--test', 'ce_geometry', '--', '--test-threads=1']
    log = out.with_suffix('.log')
    try:
        with log.open('w') as stream:
            run = subprocess.run(command, cwd=tree, env=dict(env, CE_TRACE=str(out)), stdout=stream, stderr=subprocess.STDOUT)
    finally:
        entry.unlink()
    text = log.read_text()
    if run.returncode:
        print(text[-2400:])
        run.check_returncode()
    passed = set(re.findall(r'^test (\S+) \.\.\. ok$', text, re.M))
    assert expected == passed, sorted(expected ^ passed)
    trace = out.read_text().splitlines()
    recorded = {line.split('\t', 1)[0] for line in trace}
    assert expected - recorded == set(DEPENDENCIES), sorted(expected ^ recorded)
    assert recorded <= expected and not recorded.intersection(DEPENDENCIES)
    assert len(recorded) + len(DEPENDENCIES) == len(expected)
    return dict(command=' '.join(command), cases=sorted(passed), engine_cases=sorted(recorded), rows=len(trace),
                sha256=hashlib.sha256(out.read_bytes()).hexdigest())


if __name__ == '__main__':
    rust = Path(os.environ['RUST_TREE']).resolve()
    work = Path(os.environ['TMPDIR']).resolve()
    tree = work / 'stock'
    copy(rust, tree)
    print(json.dumps(capture(tree, work / 'portable.tsv', os.environ, []), indent=2))

"""Feature lattice of build_at, build.rs lines from `vectors =` to `every_row`.

The driver compiles those original lines with each provider call turned
into a numbered request. K must make the same requests with the same
arguments in the same order, push the same sources and derive the same
flags from the recorded answers.
"""
from pathlib import Path
import re
from jobs import section, test

CASES = 1200

def driver(tree):
    rust = (tree/'apple/tool/src/build.rs').read_text()
    body = section(rust, 'vectors = vector_data.is_some();', 'let ((mut header, mut registry), router)')
    hover = r'plan\s*\.handlers\s*\.iter\(\)\s*\.any\(\|handler\| handler\.event == exact_plan::EventKind::Hover\)'
    body, n = re.subn(hover, 'selection::hover_handler(&plan)', body)
    assert n == 1
    body = body.replace('crate::selection::', 'selection::').replace('crate::admit::', 'admit::')
    assert 'crate::' not in body
    regions = {
        'FIXTURES': section(rust, 'let appearance_acceptance', 'let engine =')
                    + section(rust, 'let navigation_acceptance', 'let mut has_acceptance'),
        'INIT': section(rust, 'let (\n        mut navigation,', 'let navigation_acceptance'),
        'CANVAS': section(rust, 'let canvas = canvas_product.is_some();', 'if let Some(canvas) = canvas_product {'),
        'BODY': body,
    }
    source = Path('oracle/features.rs').read_text()
    for marker, text in regions.items():
        assert source.count('    // '+marker+'\n') == 1
        source = source.replace('    // '+marker+'\n', text+'\n')
    return source

APPS = ['hello', 'notes', 'apple-appearance', 'apple-tabs', 'apple-alerts', 'apple-navigation',
        'navigation-late-scroll-x', 'apple-vectors', 'apple-vectors-grid', 'apple-list', 'apple-fields']

def harvest(tree, work, run):
    (work/'features.rs').write_text(driver(tree))
    run(['rustc', '--edition=2021', '-O', 'features.rs'])
    return run(['./features', str(CASES), *APPS])

def words(values):
    return b''.join(v.to_bytes(4, 'little') for v in values)

def tests(lit):
    source = Path('oracle/features.lsrk').read_text()
    for row in Path('oracle/features.tsv').read_text().splitlines():
        case, context, app, asked, lines, status, flags = row.split('\t')
        triples = [tuple(int(x) for x in t.split(':')) for t in asked.split(',')] if asked else []
        answers = words(a for _, _, a in triples)
        requests = words(v for i, a, _ in triples for v in (i, a))
        source += test('features_'+case,
            f'\treturn at_products_features_case(context: {context}, app: {lit(bytes.fromhex(app))}, '
            f'answers: {lit(answers)}, requests: {lit(requests)}, script: {lit(bytes.fromhex(lines))}, '
            f'status: {status}, flags: {flags})')
    return source

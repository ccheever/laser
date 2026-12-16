"""Swift assembly of build_at, build.rs from the registry selection to TestIdentifiers.

The driver compiles those original lines. Every effect becomes an event:
a numbered provider request, a source push, a header append or a
registry append, with its argument bits and bytes. K must produce the
same events in the same order from the recorded answers.
"""
from pathlib import Path
from jobs import section, test

CASES = 1000

def driver(tree):
    rust = (tree/'apple/tool/src/build.rs').read_text()
    body = section(rust, 'let ((mut header, mut registry), router)', 'let ordinary_resident')
    for a, b in [('crate::selection::', 'selection::'),
                 ('include_str!("../../swift/InlineParagraph.swift")', '"\\u{1}InlineParagraph"'),
                 ('app_dir.join("app.ibc").is_file()', 'ibc_file(app_dir)')]:
        assert body.count(a) >= 1, a
        body = body.replace(a, b)
    assert 'crate::' not in body and 'include_str' not in body
    regions = {
        'FIXTURES': section(rust, 'let appearance_acceptance', 'let engine =')
                    + section(rust, 'let navigation_acceptance', 'let mut has_acceptance'),
        'BODY': body,
    }
    link = (tree/'apple/tool/src/build/swift_link.rs').read_text()
    source = Path('oracle/assembly.rs').read_text()
    assert source.count('// PREFIX\n') == 1
    source = source.replace('// PREFIX\n', link[link.index('impl CapturedInputs {'):])
    for marker, text in regions.items():
        assert source.count('    // '+marker+'\n') == 1
        source = source.replace('    // '+marker+'\n', text+'\n')
    return source

def harvest(tree, work, run):
    from features import APPS
    (work/'assembly.rs').write_text(driver(tree))
    run(['rustc', '--edition=2021', '-O', 'assembly.rs'])
    return run(['./assembly', str(CASES), *APPS, 'apple-images', 'apple-list-captured-inputs',
                'product-tabs', 'apple-image-captured-inputs'])

def words(values):
    return b''.join(v.to_bytes(4, 'little') for v in values)

def tests(lit):
    source = Path('oracle/assembly.lsrk').read_text()
    for row in Path('oracle/assembly.tsv').read_text().splitlines():
        case, context, more, flags, host, app, events, status, word = row.split('\t')
        rows = [e.split(':') for e in events.split(',')] if events else []
        answers = words(int(r[3]) for r in rows)
        requests = words(v for r in rows for v in (int(r[0]), int(r[1])))
        # Each payload is framed by its u32 length.
        payloads = b''.join(len(p).to_bytes(4, 'little') + p for p in (bytes.fromhex(r[2]) for r in rows))
        source += test('assembly_'+case,
            f'\treturn at_products_assembly_case(context: {context}, more: {more}, flags: {flags}, hosts: {host}, '
            f'app: {lit(bytes.fromhex(app))}, answers: {lit(answers)}, requests: {lit(requests)}, '
            f'payloads: {lit(payloads)}, status: {status}, word: {word})')
    return source

"""Swift staging of build_at, build.rs from `let ordinary_resident` through
publication::add_launch_sources.

The driver compiles those original lines. The SwiftHooks record is
published as one byte per boolean field in the order of the original
literal, then every provider call, registry append, file write and source
push is an event with its argument bits and bytes. K must produce the
same events in the same order from the recorded answers.
"""
from pathlib import Path
from jobs import section, test

CASES = 1000
# Fields of the literal that are not booleans. The caller fills them.
DATA = {'image_events': 'images::ImageEvents', 'owner': 'Owner', 'world_surface': 'Option<String>',
        'contact_surfaces': 'Vec<String>', 'delivery': 'DeliveryHooks', 'auth': 'Option<String>'}

def split(text):
    """Split a struct literal body at top-level commas."""
    parts, depth, cur = [], 0, ''
    for ch in text:
        if ch in '([{': depth += 1
        if ch in ')]}': depth -= 1
        if ch == ',' and depth == 0:
            parts.append(cur.strip()); cur = ''
        else:
            cur += ch
    if cur.strip(): parts.append(cur.strip())
    return parts

def fields(rust):
    literal = section(rust, 'let mut hooks = swift_hooks::SwiftHooks {', '..Default::default()')
    literal = literal[literal.index('{')+1:]
    return [p.split(':')[0].strip() for p in split(literal)]

def record(rust):
    names = fields(rust)
    flags = [n for n in names if n not in DATA]
    assert len(names) == len(flags)+len(DATA), names
    lines = ['    #[derive(Default)]', '    pub struct SwiftHooks {']
    lines += [f'        pub {n}: {DATA.get(n, "bool")},' for n in names]
    lines += ['        pub pinned_headers: bool,', '    }', '    impl SwiftHooks {',
              '        pub fn record(&self)->Vec<u8> {',
              '            vec!['+','.join(f'self.{n} as u8' for n in flags)+']', '        }', '    }']
    return '\n'.join(lines)

def driver(tree):
    rust = (tree/'apple/tool/src/build.rs').read_text()
    body = section(rust, 'let ordinary_resident', '    } else {\n        sources.push(root().join("apple/swift/Reference.swift"));')
    tail = section(rust, '    } else {\n        sources.push(root().join("apple/swift/Reference.swift"));', 'swift_link::compile_and_link(')
    for a, b in [('crate::selection::', 'selection::'), ('stacks_file.exists()', 'exists(&stacks_file)')]:
        assert body.count(a) >= 1, a
        body = body.replace(a, b)
    assert 'crate::' not in body+tail and 'include_str' not in body
    regions = {
        'RECORD': record(rust),
        'FIXTURES': section(rust, 'let appearance_acceptance', 'let engine =')
                    + section(rust, 'let navigation_acceptance', 'let mut has_acceptance'),
        'BODY': body,
        'TAIL': tail,
    }
    source = Path('oracle/staging.rs').read_text()
    for marker, text in regions.items():
        lead = '        ' if marker == 'BODY' else '    '
        assert source.count(lead+'// '+marker+'\n') == 1, marker
        source = source.replace(lead+'// '+marker+'\n', text+'\n')
    return source

def harvest(tree, work, run):
    from features import APPS
    (work/'staging.rs').write_text(driver(tree))
    run(['rustc', '--edition=2021', '-O', 'staging.rs'])
    return run(['./staging', str(CASES), *APPS, 'apple-images', 'apple-list-captured-inputs',
                'product-tabs', 'apple-image-captured-inputs', 'notes', 'apple-tabs', 'apple-fields',
                'apple-vectors-basic', 'apple-alerts', 'apple-navigation', 'phase-urls-two', 'scene-admission',
                'nested-paging', 'dialog-access', 'native-callbacks-two'])

def words(values):
    return b''.join(v.to_bytes(4, 'little') for v in values)

def tests(lit):
    source = Path('oracle/staging.lsrk').read_text()
    for row in Path('oracle/staging.tsv').read_text().splitlines():
        case, context, flags, host, assembled, more, extra, app, events, status, word = row.split('\t')
        rows = [e.split(':') for e in events.split(',')] if events else []
        answers = words(int(r[3]) for r in rows)
        requests = words(v for r in rows for v in (int(r[0]), int(r[1])))
        payloads = b''.join(len(p).to_bytes(4, 'little') + p for p in (bytes.fromhex(r[2]) for r in rows))
        source += test('staging_'+case,
            f'\treturn at_products_staging_case(context: {context}, flags: {flags}, hosts: {host}, '
            f'assembled: {assembled}, more: {more}, extra: {extra}, '
            f'app: {lit(bytes.fromhex(app))}, answers: {lit(answers)}, requests: {lit(requests)}, '
            f'payloads: {lit(payloads)}, status: {status}, word: {word})')
    return source

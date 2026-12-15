"""Audit the three word lists when a pinned Rust checkout is available."""
import re


def words(s):
    return re.findall(r'"([\w-]+)"', s)


def section(text, start, end):
    return text.split(start, 1)[1].split(end, 1)[0]


def check_tables(tree, root):
    src = tree / 'contract/lower/src'
    plan = (tree / 'plan/src/lib.rs').read_text()
    native = (src / 'native.rs').read_text()
    svg = (src / 'svg.rs').read_text()
    owners = section(svg, 'fn owners(', '_ => return None')
    props = words(section(svg, 'fn is_length_prop(', 'pub(crate) fn svg_only_prop'))
    for arm in re.findall(r'((?:"[\w-]+"\s*\|\s*)*"[\w-]+")\s*=>', owners):
        props.extend(words(arm))
    tables = {
        'CONTROL': words(section(native, 'const CONTROL_PROPS:', '];')),
        'HOST': words(section(plan, 'pub const RUNNER_OWNED_SOURCES:', '];'))
                + words(section(plan, 'pub fn is_account_source(', '\n}')),
        'SVG': props,
    }
    source = (root / 'native.lsrk').read_text()
    for name, keys in tables.items():
        found = section(source, 'const CL_TX_'+name+': Slice[u8]=b"', '"').split(' ')
        expected = set(keys)
        assert expected and sorted(expected) == sorted(found), (
            name, 'missing', sorted(expected-set(found)), 'extra', sorted(set(found)-expected))
    return {key: len(set(values)) for key, values in tables.items()}

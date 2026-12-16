"""Lend bounded windows to the generated u32-slice ABI on wide hosts."""
from pathlib import Path


def install(path):
    source = path.read_text()

    def before(name, code):
        nonlocal source
        marker = 'pub fn gc_history_' + name + '('
        assert source.count(marker) == 1, name
        pos = source.index('\n', source.index(marker)) + 1
        source = source[:pos] + code + source[pos:]

    # After one trailing byte the fixed-size readers decide the exact
    # refusal and its offset without inspecting any additional input.
    for name, arg, limit in [('identity_read', 'src', 17), ('signed_arg', 'raw', 5), ('cap_read', 'src', 9),
                             ('decode', 'raw', 9), ('reason', 'raw', 9)]:
        before(name, f'    let {arg} = &{arg}[..{arg}.len().min({limit})];\n')
    for name in ('identity_write', 'encode', 'reason', 'display', 'display_piece'):
        before(name, '''    let cap = dst.len().min(u32::MAX as usize);
    let dst = &mut dst[..cap];
''')
    before('display', (Path(__file__).with_name('span.rs')).read_text())
    path.write_text(source)

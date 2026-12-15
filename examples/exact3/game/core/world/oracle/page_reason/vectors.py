"""Use the observer's call sites as inputs. The panic text stays an output."""
from pathlib import Path

here = Path(__file__).parent
world = here.parents[1]
src = Path('../guards/miri.rs').read_text().splitlines()


def location(text, pos):
    row, col = pos
    assert src[row-1][col-1:].startswith(text), text
    return f'miri.rs:{row}:{col}'.encode()


data = bytearray()
for file, op, write, read in [
    ('page', 'require_mut::<Anchor>', (164,26), (169,41)),
    ('query', 'query::<&mut Anchor>', (311,27), (315,41)),
]:
    writer = location(op, write)
    reader = location('pages::<Anchor>', read)
    message = Path('../guards', file+'.txt').read_bytes()
    data.extend([len(writer),len(reader),len(message)])
    data.extend(writer + reader + message)
Path('pages.bin').write_bytes(data)
parts = ('../types', '../vendor/game/data/text', 'vendor/game/store/types',
         'holds', 'guards', 'page_reason', 'oracle/page_reason/replay')
body = '\n'.join((world/(name+'.lsrk')).read_text() for name in parts)
Path('driver.lsrk').write_text(body)
raw = ''.join('\\x%02x' % byte for byte in data)
Path('page_tests.lsrk').write_text(body + f'''
pub fn test_gc_page_reason() -> bool:
	facets no_gc, fuel
	return gc_page_reason_replay(b"{raw}")==0
''')

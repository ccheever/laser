from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
buffer, leak, tick, used, message = Path('observed.txt').read_bytes().splitlines()
assert used.split(b',') == [buffer, leak] and buffer.isascii() and leak.isascii()
data = pack('<BBQ', len(buffer), len(leak), int(tick)) + buffer + leak + message
Path('fault.bin').write_bytes(data)
parts = ('../vendor/game/data/text', '../vendor/game/data/digest', 'vendor/game/data/escape',
         'vendor/game/store/types', 'vendor/game/store/query/dense', 'vendor/game/store/store/allocator',
         'dense/geometry', 'dense/twins', 'dense/digest', 'scratch', 'scratch_text',
         'oracle/proof/games', 'proof', 'oracle/attribution/replay')
driver = '\n'.join((world/(name+'.lsrk')).read_text() for name in parts)
Path('driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % byte for byte in data)
Path('attribution_test.lsrk').write_text(driver + f'''
pub fn test_gc_ignored_attribution() -> bool:
    return gc_attribution_replay(b"{encoded}")==0
'''.replace('    return', '\treturn'))

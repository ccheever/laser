from pathlib import Path

w = Path(__file__).resolve().parents[2]
body = '\n'.join((w / f).read_text() for f in (
    '../types.lsrk', '../vendor/game/data/text.lsrk', '../vendor/game/data/digest.lsrk',
    'resources.lsrk', 'access.lsrk', 'boundary.lsrk', 'oracle/resources/replay.lsrk'))
Path('res_driver.lsrk').write_text(body)
data = ''.join('\\x%02x' % byte for byte in Path('resources.bin').read_bytes())
Path('res_tests.lsrk').write_text(body + (w / 'resource_tests.lsrk').read_text() + f'''
const GC_RESOURCE_TRACES: Slice[u8]=b"{data}"
pub fn test_gc_resources_trace() -> bool:
	facets no_gc, fuel
	return gc_resources_replay(GC_RESOURCE_TRACES)==0
''')

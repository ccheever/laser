from pathlib import Path
here = Path(__file__).parent
core = here.parents[2]
parts = ['types', 'vendor/game/data/text', 'world/vendor/game/store/types', 'world/vendor/game/store/store/allocator',
         'world/vendor/game/store/save/staged', 'world/world', 'world/staged',
         'looks/decisions', 'looks/rows', 'looks/transaction', 'world/oracle/drift/published']
driver = '\n'.join((core/(part+'.lsrk')).read_text() for part in parts)
Path('published_driver.lsrk').write_text(driver)
raw = ''.join('\\x%02x' % byte for byte in Path('published.bin').read_bytes())
Path('published_tests.lsrk').write_text(driver + f'''
pub fn test_gc_drift_publish() -> bool:
	facets fuel
	return gc_drift_publish(b"{raw}")==0
''')
